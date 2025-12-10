//! Utility functions

use crate::core::Result;

pub mod logger;
pub mod config;
pub mod memory;

pub use logger::init_logger;
pub use config::load_config;
pub use memory::{align_up, align_down};

/// Initialize Pango utilities
pub fn init() -> Result<()> {
    init_logger();
    log::info!("Pango utilities initialized");
    Ok(())
}

/// Check if running on a supported platform
pub fn check_platform() -> Result<()> {
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    
    log::info!("Platform: {} on {}", arch, os);
    
    match arch {
        "x86_64" | "aarch64" => {
            if os != "linux" {
                return Err(format!("Unsupported OS: {}. Only Linux is supported.", os).into());
            }
        }
        _ => return Err(format!("Unsupported architecture: {}", arch).into()),
    }
    
    Ok(())
}

/// Get Pango version
pub fn version() -> String {
    format!("pango {}", env!("CARGO_PKG_VERSION"))
}

/// Get build information
pub fn build_info() -> String {
    format!(
        "pango {} ({} {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        std::env::consts::OS
    )
}
