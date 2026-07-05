mod lookup;
mod simd;
mod tables;

use lookup::fold_cp;
use simd::{push_substr, skip_ascii_run};

#[allow(dead_code)]
pub(crate) fn fold_char(cp: u32) -> Option<&'static str> {
    fold_cp(cp, false)
}

pub(crate) fn ascii_fold_into(text: &str, output: &mut String) -> bool {
    fold_into(text, output, false)
}

pub(crate) fn ascii_fold_lower_into(text: &str, output: &mut String) -> bool {
    fold_into(text, output, true)
}

fn fold_into(text: &str, output: &mut String, lower: bool) -> bool {
    debug_assert!(output.is_empty(), "output string should be empty");

    if text.is_ascii() {
        if lower && text.bytes().any(|b| b.is_ascii_uppercase()) {
            output.reserve(text.len());
            push_substr(output, text, true);
            return true;
        }
        return false;
    }

    let bytes = text.as_bytes();
    let mut pos = 0usize;
    let mut deferred_start: Option<usize> = None;
    let mut changed = false;

    while pos < bytes.len() {
        let ascii_end = skip_ascii_run(bytes, pos);
        if ascii_end > pos {
            if changed {
                if let Some(start) = deferred_start.take() {
                    output.push_str(&text[start..pos]);
                }
                push_substr(output, &text[pos..ascii_end], lower);
            }
            pos = ascii_end;
            if pos >= bytes.len() {
                break;
            }
        }

        let (cp, ch_len) = match decode_utf8_char(bytes, pos) {
            Some(v) => v,
            None => {
                if changed {
                    if let Some(start) = deferred_start.take() {
                        output.push_str(&text[start..pos + 1]);
                    } else {
                        output.push_str(&text[pos..=pos]);
                    }
                }
                pos += 1;
                continue;
            }
        };

        match fold_cp(cp, lower) {
            Some(folded) => {
                if !changed {
                    output.reserve(text.len());
                    if let Some(start) = deferred_start.take() {
                        push_substr(output, &text[..start], lower);
                        output.push_str(&text[start..pos]);
                    } else {
                        push_substr(output, &text[..pos], lower);
                    }
                    changed = true;
                } else if let Some(start) = deferred_start.take() {
                    output.push_str(&text[start..pos]);
                }
                output.push_str(folded);
            }
            None => {
                if changed {
                    if let Some(start) = deferred_start.take() {
                        output.push_str(&text[start..pos + ch_len]);
                    } else {
                        output.push_str(&text[pos..pos + ch_len]);
                    }
                } else if deferred_start.is_none() {
                    deferred_start = Some(pos);
                }
            }
        }
        pos += ch_len;
    }

    if changed {
        if let Some(start) = deferred_start.take() {
            output.push_str(&text[start..]);
        }
    }

    changed
}

#[inline(always)]
fn decode_utf8_char(bytes: &[u8], pos: usize) -> Option<(u32, usize)> {
    let b0 = bytes[pos];
    if b0 < 0x80 {
        return Some((b0 as u32, 1));
    }
    if b0 < 0xE0 {
        if pos + 1 >= bytes.len() {
            return None;
        }
        let b1 = bytes[pos + 1];
        if b1 & 0xC0 != 0x80 {
            return None;
        }
        let cp = ((b0 & 0x1F) as u32) << 6 | (b1 & 0x3F) as u32;
        return Some((cp, 2));
    }
    let c = std::str::from_utf8(&bytes[pos..]).ok()?.chars().next()?;
    Some((c as u32, c.len_utf8()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fold(input: &str) -> String {
        let mut out = String::new();
        assert!(ascii_fold_into(input, &mut out));
        out
    }

    fn fold_lower(input: &str) -> String {
        let mut out = String::new();
        assert!(ascii_fold_lower_into(input, &mut out));
        out
    }

    fn unchanged(input: &str) {
        let mut out = String::new();
        assert!(!ascii_fold_into(input, &mut out));
        assert!(out.is_empty());
    }

    #[test]
    fn latin1_and_extended() {
        assert_eq!(fold("café"), "cafe");
        assert_eq!(fold("Müller"), "Muller");
        assert_eq!(fold("naïve"), "naive");
        assert_eq!(fold("résumé"), "resume");
        assert_eq!(fold("Zürich"), "Zurich");
        assert_eq!(fold("Straße"), "Strasse");
        assert_eq!(fold("Æsir"), "AEsir");
        assert_eq!(fold("æther"), "aether");
        assert_eq!(fold("œuf"), "oeuf");
    }

    #[test]
    fn punctuation_and_ligatures() {
        assert_eq!(fold("\u{2014}"), "-");
        assert_eq!(fold("\u{2018}quoted\u{2019}"), "'quoted'");
        assert_eq!(fold("\u{FB06}"), "st");
    }

    #[test]
    fn matches_table_samples() {
        let samples = [
            ('\u{00C0}', "A"),
            ('\u{00E9}', "e"),
            ('\u{00DF}', "ss"),
            ('\u{00C6}', "AE"),
            ('\u{1E9E}', "SS"),
            ('\u{2014}', "-"),
            ('\u{FB06}', "st"),
        ];
        for (c, expected) in samples {
            assert_eq!(fold_char(c as u32), Some(expected), "cp U+{:04X}", c as u32);
        }
        assert_eq!(fold_char('马' as u32), None);
        assert_eq!(fold_char('a' as u32), None);
    }

    #[test]
    fn passthrough() {
        unchanged("hello");
        unchanged("hello world");
        unchanged("日本語");
        unchanged("🦀🚀");
        unchanged("hello 世界");
    }

    #[test]
    fn lazy_output_identity() {
        unchanged("中文测试");
        unchanged("МОСКВА");
    }

    #[test]
    fn fold_lower_emits_lowercase() {
        assert_eq!(fold_lower("café"), "cafe");
        assert_eq!(fold_lower("STRAẞE"), "strasse");
        assert_eq!(fold_lower("Æ"), "ae");
    }
}
