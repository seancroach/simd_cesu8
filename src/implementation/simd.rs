use macerator::{with_simd, Scalar, Simd, Vector};

use super::fallback;

#[must_use]
#[inline]
#[with_simd]
pub fn contains_null_or_utf8_4_byte_char_header<S: Simd>(value: &[u8]) -> bool {
    #[allow(clippy::inline_always)]
    #[inline(always)]
    fn process<S: Simd>(simd: Vector<S, u8>) -> bool {
        let zero = 0x00.splat();
        let mask = 0b1111_1000.splat();
        let header = 0b1111_0000.splat();

        simd.eq(zero).any() || (simd & mask).eq(header).any()
    }

    let mut chunks = value.chunks_exact(u8::lanes::<S>());
    for chunk in &mut chunks {
        if process(Vector::<S, u8>::load(chunk)) {
            return true;
        }
    }

    let remainder = chunks.remainder();

    fallback::contains_null_or_utf8_4_byte_char_header(remainder)
}

#[must_use]
#[inline]
#[with_simd]
pub fn contains_utf8_4_byte_char_header<S: Simd>(value: &[u8]) -> bool {
    #[allow(clippy::inline_always)]
    #[inline(always)]
    fn process<S: Simd>(simd: Vector<S, u8>) -> bool {
        let mask = 0b1111_1000.splat();
        let header = 0b1111_0000.splat();

        (simd & mask).eq(header).any()
    }

    let mut chunks = value.chunks_exact(u8::lanes::<S>());
    for chunk in &mut chunks {
        if process(Vector::<S, u8>::load(chunk)) {
            return true;
        }
    }

    let remainder = chunks.remainder();

    fallback::contains_utf8_4_byte_char_header(remainder)
}
