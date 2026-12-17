//! SIMD Bridge: a portable SIMD acceleration library for Rust.
//!
//! The public API is intentionally small while the architecture-specific
//! implementations are developed behind the library boundary.

/// Returns the library version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns a short description of the library.
pub const fn description() -> &'static str {
    "Portable and ergonomic SIMD acceleration for Rust"
}
