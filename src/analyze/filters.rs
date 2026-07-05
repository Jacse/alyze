use crate::analyze::{LanguageWithStopwords, stopwords, u17_to_lower::unicode_v17_char_to_lower};

// The maximum byte length of a character, after lowercasing.
// Verified with `test_max_unicode_lowercased_length`.
const MAX_LOWERCASED_BYTE_LENGTH: usize = 4;

pub(crate) fn lowercase_chars_in_place(s: &mut String) {
    let original_byte_length = s.len();

    // Pad the string with enough space for the full lowercased output.
    // Lowercasing will, at most, expand each character to `MAX_LOWERCASED_BYTE_LENGTH` bytes.
    let additional_scratch = s.chars().count() * MAX_LOWERCASED_BYTE_LENGTH;
    s.extend(std::iter::repeat('\0').take(additional_scratch));

    // Split the string into two parts, the original and lowercased part.
    // We'll read from the original part and write to the lowercased part.
    //
    // SAFETY:
    // - The original string is UTF-8
    // - We've reserved enough space
    // - Each lowercased character is valid UTF-8
    let (original, lowercased) = s.split_at_mut(original_byte_length);
    let mut dst_idx: usize = 0;
    unsafe {
        let lowercased_bytes = lowercased.as_bytes_mut();
        for c in original.chars() {
            for lc in unicode_v17_char_to_lower(c) {
                dst_idx += lc.encode_utf8(&mut lowercased_bytes[dst_idx..]).len();
            }
        }
        assert!(
            dst_idx <= additional_scratch,
            "lowercased output should not exceed reserved space"
        );
    }

    // Truncate the extra bytes we didn't use, then drain the original part.
    s.truncate(original_byte_length + dst_idx);
    s.drain(..original_byte_length);
}

pub(crate) fn within_token_length_limit(
    s: &str,
    maximum_token_length: usize,
    is_ascii: bool,
) -> bool {
    if maximum_token_length == 0 {
        return false;
    }
    if s.len() <= maximum_token_length {
        return true;
    }
    if is_ascii {
        return false;
    }
    s.chars().nth(maximum_token_length).is_none()
}

pub(crate) fn is_stopword_in_language(language: LanguageWithStopwords, token: &str) -> bool {
    match language {
        LanguageWithStopwords::Danish => stopwords::DANISH.contains(token),
        LanguageWithStopwords::Dutch => stopwords::DUTCH.contains(token),
        LanguageWithStopwords::English => is_english_stopword(token),
        LanguageWithStopwords::Finnish => stopwords::FINNISH.contains(token),
        LanguageWithStopwords::French => stopwords::FRENCH.contains(token),
        LanguageWithStopwords::German => stopwords::GERMAN.contains(token),
        LanguageWithStopwords::Hungarian => stopwords::HUNGARIAN.contains(token),
        LanguageWithStopwords::Italian => stopwords::ITALIAN.contains(token),
        LanguageWithStopwords::Norwegian => stopwords::NORWEGIAN.contains(token),
        LanguageWithStopwords::Portuguese => stopwords::PORTUGUESE.contains(token),
        LanguageWithStopwords::Russian => stopwords::RUSSIAN.contains(token),
        LanguageWithStopwords::Spanish => stopwords::SPANISH.contains(token),
        LanguageWithStopwords::Swedish => stopwords::SWEDISH.contains(token),
    }
}

#[inline(always)]
pub(crate) fn is_english_stopword(token: &str) -> bool {
    // Same list used by Apache Lucene's EnglishAnalyzer.
    // c.f. https://github.com/apache/lucene/blob/d5d6dc079395c47cd6d12dcce3bcfdd2c7d9dc63/lucene/analysis/common/src/java/org/apache/lucene/analysis/en/EnglishAnalyzer.java#L46
    let bytes = token.as_bytes();
    match bytes.len() {
        1 => bytes[0] == b'a',
        2 => match bytes[0] {
            b'a' => matches!(bytes[1], b'n' | b's' | b't'),
            b'b' => matches!(bytes[1], b'e' | b'y'),
            b'i' => matches!(bytes[1], b'f' | b'n' | b's' | b't'),
            b'n' => bytes[1] == b'o',
            b'o' => matches!(bytes[1], b'f' | b'n' | b'r'),
            b't' => bytes[1] == b'o',
            _ => false,
        },
        3 => match bytes[0] {
            b'a' => bytes[1] == b'n' && bytes[2] == b'd' || bytes[1] == b'r' && bytes[2] == b'e',
            b'b' => bytes[1] == b'u' && bytes[2] == b't',
            b'f' => bytes[1] == b'o' && bytes[2] == b'r',
            b'n' => bytes[1] == b'o' && bytes[2] == b't',
            b't' => bytes[1] == b'h' && bytes[2] == b'e',
            b'w' => bytes[1] == b'a' && bytes[2] == b's',
            _ => false,
        },
        4 => match bytes[0] {
            b'i' => bytes[1] == b'n' && bytes[2] == b't' && bytes[3] == b'o',
            b's' => bytes[1] == b'u' && bytes[2] == b'c' && bytes[3] == b'h',
            b't' => {
                bytes[1] == b'h'
                    && matches!(
                        (bytes[2], bytes[3]),
                        (b'a', b't') | (b'e', b'n') | (b'e', b'y') | (b'i', b's')
                    )
            }
            b'w' => bytes[1] == b'i' && matches!((bytes[2], bytes[3]), (b'l', b'l') | (b't', b'h')),
            _ => false,
        },
        5 => {
            bytes[0] == b't'
                && bytes[1] == b'h'
                && bytes[2] == b'e'
                && matches!(
                    (bytes[3], bytes[4]),
                    (b'i', b'r') | (b'r', b'e') | (b's', b'e')
                )
        }
        _ => false,
    }
}

pub(crate) fn ascii_fold(text: &str, output: &mut String) -> bool {
    super::ascii_fold::ascii_fold_into(text, output)
}

pub(crate) fn ascii_fold_lower(text: &str, output: &mut String) -> bool {
    super::ascii_fold::ascii_fold_lower_into(text, output)
}

#[cfg(test)]
mod tests {
    use crate::analyze::{
        filters::{MAX_LOWERCASED_BYTE_LENGTH, is_english_stopword, lowercase_chars_in_place},
        u17_to_lower::unicode_v17_char_to_lower,
    };

    #[test]
    fn test_max_unicode_lowercased_length() {
        let mut max_lowercased_byte_len = 0;
        for c in 0..=char::MAX as u32 {
            if let Some(c) = char::from_u32(c) {
                let lowercased_byte_length =
                    unicode_v17_char_to_lower(c).map(|lc| lc.len_utf8()).sum();
                max_lowercased_byte_len = max_lowercased_byte_len.max(lowercased_byte_length);
            }
        }
        assert_eq!(max_lowercased_byte_len, MAX_LOWERCASED_BYTE_LENGTH);
    }

    #[test]
    fn test_lowercase_chars_in_place() {
        let cases: &[(&str, &str)] = &[
            ("", ""),
            ("a", "a"),
            ("A", "a"),
            ("Hello, World!", "hello, world!"),
            ("ABC123xyz!?", "abc123xyz!?"),
            ("CAFÉ", "café"),
            ("ÄÖÜß", "äöüß"),
            ("ΣΟΦΊΑ", "σοφία"),
            ("МОСКВА", "москва"),
            ("ẞ", "ß"),
            ("STRAẞE", "straße"),
            ("İ", "i\u{0307}"),
            ("İSTANBUL", "i\u{0307}stanbul"),
            ("𝐀", "𝐀"),
            ("𝐇𝐄𝐋𝐋𝐎", "𝐇𝐄𝐋𝐋𝐎"),
            ("中文测试", "中文测试"),
            ("日本語", "日本語"),
            ("🦀🚀✨", "🦀🚀✨"),
            ("Hello 世界 ÄÖÜ", "hello 世界 äöü"),
            ("A1 Σ 中 𝐗 İ", "a1 σ 中 𝐗 i\u{0307}"),
            (
                "İİİİİİİİİİ",
                "i\u{0307}i\u{0307}i\u{0307}i\u{0307}i\u{0307}\
             i\u{0307}i\u{0307}i\u{0307}i\u{0307}i\u{0307}",
            ),
            (
                "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG 0123456789",
                "the quick brown fox jumps over the lazy dog 0123456789",
            ),
            ("𐐀", "𐐨"),
            ("𐐂𐐄𐐆", "𐐪𐐬𐐮"),
        ];

        for (input, expected) in cases {
            let mut s = input.to_string();
            lowercase_chars_in_place(&mut s);
            assert_eq!(&s, *expected, "input: {input:?}");
        }
    }

    #[test]
    fn test_english_stopwords() {
        for stopword in [
            "a", "an", "and", "are", "as", "at", "be", "but", "by", "for", "if", "in", "into",
            "is", "it", "no", "not", "of", "on", "or", "such", "that", "the", "their", "then",
            "there", "these", "they", "this", "to", "was", "will", "with",
        ] {
            assert!(is_english_stopword(stopword), "stopword: {stopword}");
        }

        for token in ["", "The", "therefore", "within", "hello", "中文"] {
            assert!(!is_english_stopword(token), "token: {token}");
        }
    }
}
