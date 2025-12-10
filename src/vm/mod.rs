//! Virtual Machine management

use crate::core::{Result, Config};
use crate::hypervisor::Hypervisor;

pub struct VirtualMachine {
    config: Config,
    state: VmState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VmState {
    Created,
    Running,
    Paused,
    Stopped,
}

impl VirtualMachine {
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            config,
            state: VmState::Created,
        })
    }

    pub fn start(&mut self) -> Result<()> {
        if self.state != VmState::Created {
            return Err("VM must be in Created state to start".into());
        }

        log::info!("Starting VM with configuration: {:?}", self.config);
        
        // Initialize hypervisor
        #[cfg(target_os = "linux")]
        {
            crate::hypervisor::kvm::KvmHypervisor::init()?;
        }
        
        self.state = VmState::Running;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<()> {
        if self.state != VmState::Running {
            return Err("VM must be running to pause".into());
        }

        log::info!("Pausing VM");
        self.state = VmState::Paused;
        Ok(())
    }

    pub fn resume(&mut self) -> Result<()> {
        if self.state != VmState::Paused {
            return Err("VM must be paused to resume".into());
        }

        log::info!("Resuming VM");
        self.state = VmState::Running;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        if self.state == VmState::Stopped {
            return Ok(());
        }

        log::info!("Stopping VM");
        self.state = VmState::Stopped;
        Ok(())
    }

    pub fn state(&self) -> VmState {
        self.state
    }

    pub fn config(&self) -> &Config {
        &self.config
    }
}
