# Implementation Plan

[Overview]
Build a Rust console application for Windows that accepts CBR/CBZ comic archive files as drag-and-drop arguments, crops all page images by removing uniform-color borders, and saves the result as a new CBZ archive with `_cropped` suffix in the same directory.

The application will be a single binary compiled for Windows (x86_64-pc-windows-msvc or gnu). Users drag one or more `.cbr` or `.cbz` files onto the executable — the file paths arrive as `std::env::args()`. Each archive is processed sequentially: images are extracted in memory, each image is auto-cropped to remove uniform-color borders (any solid color — white, black, grey, etc.), and the results are repacked into a new `.cbz` (ZIP) file alongside the original.

CBZ files are standard ZIP archives and are handled natively via the `zip` crate. CBR files are RAR archives; since creating RAR requires a proprietary encoder, output is always CBZ. For reading CBR, the `unrar` crate (which wraps the free unrar C library) will be used. Because building the `unrar` crate on Windows requires the unrar source or a pre-built lib, a simpler alternative is to use the `compress-tools` crate (libarchive). However, the most pragmatic zero-native-dep approach for Windows is to use the `sevenz-rust` crate which supports RAR5, or fall back to shelling out to `7z.exe`. The cleanest self-contained solution is: use `zip` for CBZ and `sevenz-rust` for CBR (supports RAR read-only).

Border detection algorithm: sample the four corner pixels of each image to determine the dominant border color. Then scan inward from each edge (top, bottom, left, right) row-by-row / column-by-column until a row/column contains a pixel that differs from the border color by more than a configurable tolerance threshold (default: 10 out of 255 per channel). The resulting bounding box is used to crop the image.

[Types]
Define core data types for archive handling and crop configuration.

```rust
/// Supported input archive formats
enum ArchiveFormat {
    Cbz, // ZIP-based
    Cbr, // RAR-based
}

/// A single page extracted from the archive
struct PageEntry {
    filename: String,       // original filename inside archive (used for sort order)
    data: Vec<u8>,          // raw image bytes (JPEG, PNG, WebP, etc.)
}

/// Crop configuration
struct CropConfig {
    tolerance: u8,          // max per-channel difference to still be considered "border color"
                            // default: 10
}

/// Result of cropping one page
struct CropResult {
    filename: String,
    data: Vec<u8>,          // re-encoded image bytes
}
```

[Files]
Create a new Cargo project with the following structure.

- **New files:**
  - `Cargo.toml` — project manifest with dependencies
  - `src/main.rs` — entry point: parse args, iterate files, call process_archive
  - `src/archive.rs` — extract pages from CBZ/CBR, pack pages into CBZ
  - `src/crop.rs` — image border detection and cropping logic
  - `src/error.rs` — unified error type using `thiserror`

- **No existing files** (new project)

[Functions]
All functions are new.

**`src/main.rs`**
- `fn main()` — collect `std::env::args().skip(1)`, print usage if empty, call `process_file` for each path, print per-file success/error summary.

**`src/archive.rs`**
- `fn detect_format(path: &Path) -> Result<ArchiveFormat>` — check file extension (case-insensitive `.cbz` → Cbz, `.cbr` → Cbr).
- `fn extract_cbz(path: &Path) -> Result<Vec<PageEntry>>` — open ZIP with `zip::ZipArchive`, iterate entries, skip non-image files (filter by extension: jpg, jpeg, png, webp, gif, bmp), collect into `Vec<PageEntry>` sorted by filename.
- `fn extract_cbr(path: &Path) -> Result<Vec<PageEntry>>` — read RAR using `sevenz_rust::decompress_file` into a temp dir or in-memory, collect image entries sorted by filename. Alternative: use `unrar` crate.
- `fn pack_cbz(pages: Vec<CropResult>, dest: &Path) -> Result<()>` — create ZIP file at `dest`, write each page using `zip::ZipWriter`, compression method `Stored` (images are already compressed) or `Deflated`.

**`src/crop.rs`**
- `fn detect_border_color(img: &DynamicImage) -> Rgba<u8>` — sample the four corner pixels (top-left, top-right, bottom-left, bottom-right), return the most common color (majority vote or average if all similar).
- `fn crop_image(img: DynamicImage, config: &CropConfig) -> DynamicImage` — call `detect_border_color`, scan each edge to find crop bounds, return `img.crop_imm(x, y, w, h)`.
- `fn pixel_matches_border(pixel: Rgba<u8>, border: Rgba<u8>, tolerance: u8) -> bool` — return true if all channels differ by ≤ tolerance.
- `fn find_crop_bounds(img: &DynamicImage, border: Rgba<u8>, tolerance: u8) -> (u32, u32, u32, u32)` — returns `(x, y, width, height)`. Scans top→down for first non-border row, bottom→up, left→right, right→left.
- `fn process_page(entry: PageEntry, config: &CropConfig) -> Result<CropResult>` — decode bytes with `image::load_from_memory`, call `crop_image`, re-encode to original format (JPEG at quality 95 if original was JPEG, PNG otherwise), return `CropResult`.

**`src/error.rs`**
- `enum AppError` with variants: `Io(std::io::Error)`, `Zip(zip::result::ZipError)`, `Image(image::ImageError)`, `UnsupportedFormat(String)`, `SevenZ(String)`. Implement `Display` and `From` conversions via `thiserror`.

[Classes]
No classes (Rust structs without methods beyond free functions).

All logic is in free functions grouped by module. No trait implementations beyond standard derives (`Debug`, `Clone`) and the error trait implementations in `error.rs`.

[Dependencies]
Add to `Cargo.toml` under `[dependencies]`.

```toml
[dependencies]
image = "0.25"           # image decoding/encoding/cropping
zip = "2"                # CBZ read/write
sevenz-rust = "0.6"      # CBR (RAR) reading — pure Rust, no native deps
thiserror = "1"          # ergonomic error types

[profile.release]
opt-level = 3
lto = true
strip = true
```

**Note on CBR/RAR:** `sevenz-rust` supports 7z and ZIP natively; RAR support is read-only via the `compress` feature. If RAR5 files are not handled, the app will print an error for that file and continue. An alternative is `unrar` crate but it requires native unrar library compilation.

Verify `sevenz-rust` RAR support by checking its feature flags. If RAR is unsupported, fall back to: attempt to shell out to `7z.exe` (if on PATH) using `std::process::Command`.

[Testing]
Manual testing is the primary strategy for this CLI tool.

- Create test CBZ files manually (rename a ZIP of JPEGs to .cbz).
- Verify output `_cropped.cbz` opens correctly in a comic viewer.
- Verify pages with white borders are cropped.
- Verify pages with black borders are cropped.
- Verify pages with no borders are unchanged (or minimally changed).
- No automated test suite required for v1, but `src/crop.rs` functions should be written to be unit-testable (pure functions taking `DynamicImage`).

Optional unit tests in `src/crop.rs`:
```rust
#[cfg(test)]
mod tests {
    // test find_crop_bounds with a synthetically created image
}
```

[Implementation Order]
Implement in dependency order to ensure each piece compiles before building on top of it.

1. Run `cargo new autocrop --name autocrop` to scaffold the project
2. Edit `Cargo.toml` to add all dependencies
3. Create `src/error.rs` with `AppError` enum
4. Create `src/crop.rs` with `detect_border_color`, `pixel_matches_border`, `find_crop_bounds`, `crop_image`, `process_page`
5. Create `src/archive.rs` with `detect_format`, `extract_cbz`, `extract_cbr`, `pack_cbz`
6. Implement `src/main.rs` with `main` function tying everything together
7. Run `cargo build` and fix any compilation errors
8. Run `cargo build --release` to produce the final `.exe`
9. Test by dragging a real CBZ file onto the built executable
10. Verify output archive opens correctly and pages are properly cropped