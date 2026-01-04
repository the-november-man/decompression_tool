# Rust ZIP File Extractor

## Overview
This project is a simple command-line utility written in Rust that extracts the contents of a ZIP archive.  
It was created as a learning project to practice real-world file handling, archive processing, safe path validation, and basic error handling in Rust.

The tool opens a ZIP file, iterates through its entries, safely extracts files and directories, restores permissions on Unix systems, and prints useful extraction details during execution.

## Usage

Build and run the program by passing the ZIP file you want to extract:

```bash
cargo run -- <zip_file>
```

Example:

```bash
cargo run -- sample.zip
```

A sample zip file has been added to the repository which generated the Sample directory.  
  
During execution, the program:
- Extracts all files and directories from the ZIP archive
- Prints file names, sizes, and comments (if present)
- Restores original file permissions on Unix systems when available

---

This project is intentionally kept simple and beginner-friendly to focus on understanding Rust fundamentals. Comments have been added for a better undersatnding of what the code does.
