//! This module contains certain implementation details that are used for
//! optimization purposes.
//!
//! THIS MODULE IS NOT PART OF THE PUBLIC API AND IS SEMVER EXEMPT.

pub mod fallback;
pub mod simd;
#[cfg(any(feature = "bench", not(feature = "nightly")))]
pub mod word;

pub use self::simd as active;
