#![forbid(unsafe_code)]

//! Pure Rust `pixelbot-core`.
//!
//! The public API is the original core surface: [`PixelQueueCore`], [`CoreHandle`],
//! [`init_core`] and [`get_instance`]. The characterization replay helper is test-only
//! (`#[cfg(test)]` in `port.rs`) and is not exported.

pub mod port;

pub use port::{get_instance, init_core, CoreHandle, PixelQueueCore};
