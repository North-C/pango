//! Hypervisor abstraction layer

use crate::core::Result;

pub mod kvm;
pub mod vmx;

#[derive(Debug, Clone, Copy)]
pub enum HypervisorType {
    KVM,
    VMX,
}

pub trait Hypervisor {
    /// Check if hypervisor is available
    fn is_available() -> bool;
    
    /// Initialize the hypervisor
    fn init() -> Result<()>;
    
    /// Create a new virtual machine
    fn create_vm() -> Result<Box<dyn VirtualMachine>>;
}

pub trait VirtualMachine {
    /// Allocate memory for the VM
    fn allocate_memory(&mut self, size: usize) -> Result<()>;
    
    /// Create a virtual CPU
    fn create_vcpu(&mut self) -> Result<Box<dyn VirtualCpu>>;
    
    /// Run the VM
    fn run(&mut self) -> Result<()>;
}

pub trait VirtualCpu {
    /// Set CPU registers
    fn set_registers(&mut self, regs: &CpuRegisters) -> Result<()>;
    
    /// Get CPU registers
    fn get_registers(&self) -> Result<CpuRegisters>;
    
    /// Run the CPU
    fn run(&mut self) -> Result<VcpuExit>;
}

#[derive(Debug, Clone)]
pub struct CpuRegisters {
    // Architecture-specific registers
    // This is a placeholder - actual implementation would have arch-specific fields
}

#[derive(Debug, Clone)]
pub enum VcpuExit {
    Halt,
    IoIn(u64, Vec<u8>),
    IoOut(u64, Vec<u8>),
    MmioRead(u64, Vec<u8>),
    MmioWrite(u64, Vec<u8>),
    Unknown,
}
