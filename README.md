# Pango

An experimental microVM supporting x86_64 and AArch64 architectures.

## Features

- **Multi-architecture support**: x86_64 and AArch64
- **Lightweight**: Minimal overhead compared to traditional VMs
- **Fast startup**: Quick boot times for microVMs
- **Linux KVM**: Uses Linux Kernel-based Virtual Machine for efficient virtualization

## Architecture

Pango is built with a modular architecture:

- `src/arch/`: Architecture-specific code (x86_64, AArch64)
- `src/core/`: Core VM functionality
- `src/hypervisor/`: Hypervisor abstraction layer
- `src/vm/`: VM lifecycle management
- `src/utils/`: Utility functions

## Building

### Prerequisites

- Rust 1.70+ (for 2021 edition)
- Linux with KVM support
- For x86_64: Intel VT-x or AMD-V CPU
- For AArch64: ARM Virtualization extensions

### Build from source

\`\`\`bash
git clone https://github.com/yourusername/pango.git
cd pango
cargo build --release
\`\`\`

## Usage

### Basic usage

\`\`\`bash
# Run with kernel image
./target/release/pango --kernel /path/to/kernel

# With custom memory size
./target/release/pango --kernel /path/to/kernel --memory 1024

# With configuration file
./target/release/pango --config vm.conf --kernel /path/to/kernel
\`\`\`

### Configuration

Create a configuration file (TOML format):

\`\`\`toml
[memory]
size_mb = 512

[cpu]
count = 1

[kernel]
path = "/path/to/kernel"

[devices]
console = true
network = true
\`\`\`

## Development

### Running tests

\`\`\`bash
cargo test
\`\`\`

### Development build

\`\`\`bash
cargo build
\`\`\`

### Formatting

\`\`\`bash
cargo fmt
\`\`\`

### Linting

\`\`\`bash
cargo clippy
\`\`\`

## Architecture Support

### x86_64

- Intel VT-x or AMD-V support required
- Long mode (64-bit) support
- EPT/NPT for memory virtualization

### AArch64

- ARM Virtualization extensions required
- Stage 2 translation for memory virtualization
- GIC (Generic Interrupt Controller) support

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## License

This project is dual-licensed under either:

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
  https://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  https://opensource.org/licenses/MIT)

at your option.

## Status

This is an experimental project. APIs may change, and not all features are implemented yet.

- [x] Basic project structure
- [x] Multi-architecture support
- [ ] Complete x86_64 implementation
- [ ] Complete AArch64 implementation
- [ ] Device emulation
- [ ] Network support
- [ ] Storage support
- [ ] Comprehensive testing
