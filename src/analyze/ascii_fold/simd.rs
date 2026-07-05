#[inline(always)]
pub(super) fn skip_ascii_run(bytes: &[u8], mut pos: usize) -> usize {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            return unsafe { skip_ascii_run_avx2(bytes, pos) };
        }
    }

    while pos < bytes.len() && bytes[pos] < 0x80 {
        pos += 1;
    }
    pos
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn skip_ascii_run_avx2(bytes: &[u8], mut pos: usize) -> usize {
    use std::arch::x86_64::{__m256i, _mm256_loadu_si256, _mm256_movemask_epi8};

    while pos + 32 <= bytes.len() {
        let chunk = _mm256_loadu_si256(bytes.as_ptr().add(pos) as *const __m256i);
        let mask = _mm256_movemask_epi8(chunk) as u32;
        if mask != 0 {
            return pos + mask.trailing_zeros() as usize;
        }
        pos += 32;
    }
    while pos < bytes.len() && bytes[pos] < 0x80 {
        pos += 1;
    }
    pos
}

#[inline(always)]
pub(super) fn lowercase_ascii_run(bytes: &mut [u8], start: usize, end: usize) {
    for b in &mut bytes[start..end] {
        if b.is_ascii_uppercase() {
            *b |= 0x20;
        }
    }
}

#[inline(always)]
pub(super) fn push_substr(output: &mut String, s: &str, lower: bool) {
    if s.is_empty() {
        return;
    }
    if !lower || !s.is_ascii() {
        output.push_str(s);
        return;
    }
    let start = output.len();
    output.push_str(s);
    let end = output.len();
    lowercase_ascii_run(unsafe { output.as_bytes_mut() }, start, end);
}
