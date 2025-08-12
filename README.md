# Filorg

A command-line file organization tool written in Rust that automatically sorts files into directories based on their extensions.

## Overview

Filorg is a powerful yet simple file organization utility that helps you declutter directories by automatically categorizing and moving files into appropriate subdirectories. The tool analyzes file extensions and organizes files into logical categories such as Images, Documents, Videos, Audio, and more.

## Features

- Sorts files by extension into organized folders
- Simulation mode to preview changes
- Summary reports showing file counts
- Test file generation for trying the tool
- Cross-platform support

## Installation

### Prerequisites

Install Rust and Cargo:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Building from Source

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd filorg
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. The executable will be available at `target/release/filorg`

4. (Optional) Add to your PATH or create an alias:
   ```bash
   # Add to ~/.bashrc or ~/.zshrc for permanent access
   alias filorg='/path/to/filorg/target/release/filorg'
   
   # Or copy to a directory in your PATH
   sudo cp target/release/filorg /usr/local/bin/
   ```

## Usage

**Note**: The following examples assume you're running the executable from the project directory. If you've installed it to your PATH or created an alias, you can replace `./target/release/filorg` with just `filorg`.

### Basic Usage

Organize files in a specific directory:
```bash
./target/release/filorg /path/to/directory
```

### Command-Line Options

- `--simulate, -s`: Preview organization without moving files
- `--create-test`: Generate test files for demonstration
- `--help, -h`: Display help information
- `--version, -V`: Show version information

### Examples

Preview what files would be organized:
```bash
./target/release/filorg /home/user/Downloads --simulate
```

Create test files for demonstration:
```bash
./target/release/filorg /tmp/test-directory --create-test
```

Organize files:
```bash
./target/release/filorg /home/user/Downloads
```

## File Categories

Filorg organizes files into the following categories:

| Category | File Extensions |
|----------|----------------|
| **Text** | txt |
| **Image** | jpg, png |
| **Video** | mp4, mkv |
| **Audio** | mp3, wav |
| **Document** | pdf, doc, docx, xlsx |
| **Presentation** | ppt, pptx |
| **Compressed Files** | zip, rar, 7z, tar |
| **Miscellaneous** | All other file types |