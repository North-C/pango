//! Pango - An experimental microvm
//! 
//! This library provides the core functionality for the Pango microVM,
//! supporting both x86_64 and aarch64 architectures.

pub mod arch;
pub mod core;
pub mod hypervisor;
pub mod vm;
pub mod utils;

#[cfg(target_arch = "x86_64")]
pub use arch::x86_64 as current_arch;

#[cfg(target_arch = "aarch64")]
pub use arch::aarch64 as current_arch;

/// Common error types for Pango
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
