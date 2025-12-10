//! Core functionality for Pango microVM

use std::path::Path;

pub mod config;
pub mod memory;
pub mod device;

pub use config::{Config, MemoryConfig};
pub use memory::{MemoryManager, GuestMemory};
pub use device::{DeviceManager, Device};

/// Result type for core operations
pub type Result<T> = std::result::Result<T, CoreError>;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Memory error: {0}")]
    Memory(String),
    
    #[error("Device error: {0}")]
    Device(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// The main Pango VM structure
pub struct PangoVM {
    config: Config,
    memory: MemoryManager,
    devices: DeviceManager,
}

impl PangoVM {
    pub fn new(config: Config) -> Result<Self> {
        let memory = MemoryManager::new(&config.memory)?;
        let devices = DeviceManager::new();

        Ok(Self {
            config,
            memory,
            devices,
        })
    }

    pub fn start(&mut self) -> Result<()> {
        log::info!("Starting Pango VM with configuration: {:?}", self.config);
        
        // Initialize memory
        self.memory.initialize()?;
        
        // Initialize devices
        self.devices.initialize()?;
        
        // Start architecture-specific VM
        #[cfg(target_arch = "x86_64")]
        {
            crate::arch::x86_64::init_vm()?;
        }
        
        #[cfg(target_arch = "aarch64")]
        {
            crate::arch::aarch64::init_vm()?;
        }
        
        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        log::info!("Stopping Pango VM");
        // TODO: Implement cleanup
        Ok(())
    }
}
