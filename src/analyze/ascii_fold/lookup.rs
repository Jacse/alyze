use super::tables::{
    GENERAL_PUNCTUATION, GENERAL_PUNCTUATION_LOWER, LATIN_1, LATIN_1_LOWER, LATIN_EXT_A,
    LATIN_EXT_A_LOWER, LATIN_EXT_ADDITIONAL, LATIN_EXT_ADDITIONAL_LOWER, LATIN_EXT_B,
    LATIN_EXT_B_LOWER,     REPL, REPL_LOWER, SPARSE, SPARSE_BITMAP, SPARSE_MAX, SPARSE_MIN,
};

#[inline(always)]
pub(super) fn fold_cp(cp: u32, lower: bool) -> Option<&'static str> {
    let idx = lookup_idx(cp, lower)?;
    if idx == 0 {
        None
    } else if lower {
        Some(REPL_LOWER[idx as usize])
    } else {
        Some(REPL[idx as usize])
    }
}

#[inline(always)]
fn lookup_idx(cp: u32, lower: bool) -> Option<u16> {
    let idx = match cp {
        0x00C0..=0x00FF => {
            let table = if lower { &LATIN_1_LOWER } else { &LATIN_1 };
            table[(cp - 0x00C0) as usize]
        }
        0x0100..=0x017F => {
            let table = if lower { &LATIN_EXT_A_LOWER } else { &LATIN_EXT_A };
            table[(cp - 0x0100) as usize]
        }
        0x0180..=0x024F => {
            let table = if lower { &LATIN_EXT_B_LOWER } else { &LATIN_EXT_B };
            table[(cp - 0x0180) as usize]
        }
        0x1E00..=0x1EFF => {
            let table = if lower {
                &LATIN_EXT_ADDITIONAL_LOWER
            } else {
                &LATIN_EXT_ADDITIONAL
            };
            table[(cp - 0x1E00) as usize]
        }
        0x2000..=0x206F => {
            let table = if lower {
                &GENERAL_PUNCTUATION_LOWER
            } else {
                &GENERAL_PUNCTUATION
            };
            table[(cp - 0x2000) as usize]
        }
        _ => return fold_sparse(cp, lower),
    };
    Some(idx)
}

#[inline]
fn fold_sparse(cp: u32, lower: bool) -> Option<u16> {
    if cp < SPARSE_MIN || cp > SPARSE_MAX {
        return None;
    }
    if cp < 65536 {
        let bit = 1 << (cp & 63);
        if SPARSE_BITMAP[(cp >> 6) as usize] & bit == 0 {
            return None;
        }
    }
    let mut lo = 0usize;
    let mut hi = SPARSE.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let key = SPARSE[mid].0;
        if key == cp {
            return Some(if lower { SPARSE[mid].2 } else { SPARSE[mid].1 });
        }
        if key < cp {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}
