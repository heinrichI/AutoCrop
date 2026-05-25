# Tech Context — AutoCrop

## Technologies Used
- **Language:** Rust (edition 2021)
- **Build System:** Cargo
- **Target:** Windows (x86_64-pc-windows-msvc)

## Dependencies
| Crate | Version | Purpose |
|-------|---------|---------|
| `image` | 0.25 | Image decoding, encoding, cropping |
| `zip` | 2 | CBZ (ZIP) reading and writing |
| `tempfile` | 3 | Temporary directory for CBR extraction |
| `thiserror` | 2 | Ergonomic error types |

## Development Setup
1. Install Rust via [rustup.rs](https://rustup.rs/)
2. Clone/copy the project
3. Build with `cargo build` (debug) or `cargo build --release` (optimized)
4. The binary is at `autocrop/target/release/autocrop.exe`

## Technical Constraints
- **CBR support** requires `7z.exe` on PATH (7-Zip installed). Without it, CBR files produce a clear error message.
- Output is always CBZ (ZIP) — RAR output requires proprietary encoder
- JPEG images are re-encoded at quality 95 to balance size/quality
- Non-JPEG images are re-encoded as PNG
- Border detection tolerance is fixed at 10/255 per channel

## Tool Usage Patterns
- **Build:** `cargo build --release`
- **Run:** `path\to\autocrop.exe file.cbz [file2.cbr ...]`
- **Drag-and-drop works** by dropping files onto the .exe in Windows Explorer

## Build Configuration (release)
```toml
[profile.release]
opt-level = 3
lto = true
strip = true
```

This produces a ~3 MB binary with full optimization and stripped symbols.