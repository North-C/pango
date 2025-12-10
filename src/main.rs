use clap::{Arg, Command};
use log::{info, error};
use std::process;

mod arch;
mod core;
mod hypervisor;
mod vm;
mod utils;

#[cfg(target_arch = "x86_64")]
use arch::x86_64 as current_arch;

#[cfg(target_arch = "aarch64")]
use arch::aarch64 as current_arch;

fn main() {
    env_logger::init();

    let matches = Command::new("pango")
        .version("0.1.0")
        .about("An experimental microvm supporting x86 and arm64 architectures")
        .arg(
            Arg::new("config")
                .short(c)
                .long("config")
                .value_name("FILE")
                .help("Sets a custom config file")
        )
        .arg(
            Arg::new("kernel")
                .short(k)
                .long("kernel")
                .value_name("FILE")
                .help("Path to kernel image")
                .required(true)
        )
        .arg(
            Arg::new("memory")
                .short(m)
                .long("memory")
                .value_name("SIZE")
                .help("Memory size in MB")
                .default_value("512")
        )
        .get_matches();

    info!("Starting Pango MicroVM on {} architecture", std::env::consts::ARCH);

    let kernel_path = matches.get_one::<String>("kernel").unwrap();
    let memory_size: u64 = matches.get_one::<String>("memory")
        .unwrap()
        .parse()
        .unwrap_or_else(|_| {
            error!("Invalid memory size");
            process::exit(1);
        });

    info!("Kernel: {}", kernel_path);
    info!("Memory: {} MB", memory_size);

    match current_arch::init_vm() {
        Ok(vm) => {
            info!("VM initialized successfully");
            // TODO: Load kernel and start VM
        }
        Err(e) => {
            error!("Failed to initialize VM: {}", e);
            process::exit(1);
        }
    }
}
