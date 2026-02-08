# rget 🦀

A fast, simple, and reliable file download utility written in Rust - like `wget`, but with a beautiful progress bar!

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-blue.svg?style=for-the-badge)

## Features ✨

- 📥 Download files from any URL
- 📊 Beautiful progress bar with download speed and ETA
- 🚀 Fast async downloads with streaming
- 💾 Memory efficient (streams data directly to disk)
- 🎯 Automatic filename detection from URL or headers
- ⚡ Built with Rust for speed and reliability

## Demo
```bash
$ rget https://example.com/large-file.pdf
Downloading from: https://example.com/large-file.pdf
⠁ [00:00:15] [████████████████▓▓▓▓░░░░░░░░] 2.5MB/5.8MB (170KB/s, 00:00:19)
Successfully downloaded to: large-file.pdf
```

## Installation 

### Prerequisites

Make sure you have Rust installed. If not, install it from [rustup.rs](https://rustup.rs/):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Option 1: Install from Source (Recommended)
```bash
# Clone the repository
git clone https://github.com/yourusername/rget.git
cd rget

# Install globally
cargo install --path .

# Now you can use rget from anywhere!
rget https://example.com/file.pdf
```

### Option 2: Build and Use Locally
```bash
# Clone the repository
git clone https://github.com/yourusername/rget.git
cd rget

# Build in release mode
cargo build --release

# The binary will be at target/release/rget
./target/release/rget https://example.com/file.pdf
```

### Option 3: Manual Installation

**Linux/macOS:**
```bash
# Build the project
cargo build --release

# Copy to a directory in your PATH
sudo cp target/release/rget /usr/local/bin/

# Make it executable
sudo chmod +x /usr/local/bin/rget
```

**Windows:**
```powershell
# Build the project
cargo build --release

# Copy to a directory in your PATH (e.g., C:\Program Files\rget)
copy target\release\rget.exe "C:\Program Files\rget\"

# Add C:\Program Files\rget to your system PATH
```

## Usage 📖

### Basic Usage
```bash
# Download a file
rget <URL>

# Examples:
rget https://example.com/file.pdf
rget https://releases.ubuntu.com/22.04/ubuntu-22.04.3-desktop-amd64.iso
rget https://sample-videos.com/video321/mp4/720/big_buck_bunny_720p_1mb.mp4
```

### Help
```bash
rget --help
```

## How It Works 

1. **Makes an HTTP GET request** to the provided URL
2. **Extracts the filename** from the URL path or `Content-Disposition` header
3. **Streams the file** directly to disk (memory efficient)
4. **Shows a progress bar** with:
   - Download speed
   - Bytes downloaded / Total size
   - Estimated time remaining (ETA)
   - Visual progress indicator

## Test URLs 

Try these URLs to test `rget`:
```bash
# Small file (~1MB)
rget https://www.africau.edu/images/default/sample.pdf

# Medium file (~10MB)
rget https://sample-videos.com/video321/mp4/720/big_buck_bunny_720p_1mb.mp4

# Large file (government document)
rget https://www.govinfo.gov/content/pkg/BUDGET-2023-BUD/pdf/BUDGET-2023-BUD.pdf
```

## Uninstall 🗑️
```bash
# If installed via cargo
cargo uninstall rget

# If installed manually, remove the binary
sudo rm /usr/local/bin/rget  # Linux/macOS
```

## Dependencies 

- **[clap](https://github.com/clap-rs/clap)** - Command line argument parsing
- **[reqwest](https://github.com/seanmonstar/reqwest)** - HTTP client
- **[tokio](https://github.com/tokio-rs/tokio)** - Async runtime
- **[futures](https://github.com/rust-lang/futures-rs)** - Async stream utilities
- **[indicatif](https://github.com/console-rs/indicatif)** - Progress bar

## Development 
```bash
# Clone the repo
git clone https://github.com/yourusername/rget.git
cd rget

# Run in development mode
cargo run -- https://example.com/file.pdf

# Run tests (if you add them)
cargo test

# Check code
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy
```

## Building for Multiple Platforms 
```bash
# Install cross-compilation tool
cargo install cross

# Build for Linux
cross build --release --target x86_64-unknown-linux-gnu

# Build for Windows
cross build --release --target x86_64-pc-windows-gnu

# Build for macOS
cross build --release --target x86_64-apple-darwin
```

Binaries will be in `target/<platform>/release/`

## Improvement 

- [ ] Resume interrupted downloads
- [ ] Multiple simultaneous downloads
- [ ] Retry logic for failed downloads
- [ ] Custom output filename (`-O` flag)
- [ ] Quiet mode (no progress bar)
- [ ] Download to specific directory
- [ ] HTTP authentication support
- [ ] Proxy support
- [ ] Mirror/recursive download support


## Acknowledgments 

- Inspired by [wget](https://www.gnu.org/software/wget/) and this [post](https://mattgathu.dev/2017/08/29/writing-cli-app-rust.html)

