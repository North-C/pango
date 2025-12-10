//! Architecture-specific modules

#[cfg(target_arch = "x86_64")]
pub mod x86_64;

#[cfg(target_arch = "aarch64")]
pub mod aarch64;

/// Common trait for all architectures
pub trait ArchVM {
    /// Initialize the virtual machine
    fn init_vm() -> crate::Result<()>;
    
    /// Configure CPU registers
    fn setup_cpu() -> crate::Result<()>;
    
    /// Set up memory mapping
    fn setup_memory() -> crate::Result<()>;
    
    /// Handle interrupts
    fn handle_interrupt() -> crate::Result<()>;
}
