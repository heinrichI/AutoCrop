# System Patterns — AutoCrop

## Architecture Overview
The application is a single-threaded Rust binary with three modules plus main:

```
main.rs          → arg parsing, per-file orchestration
archive.rs       → archive format detection, extraction, packing
crop.rs          → image border detection, cropping, re-encoding
error.rs         → unified error types
```

## Key Patterns

### Module Pattern: Free Functions
All logic is implemented as free functions (no struct methods). This keeps the code simple and testable. Each module exposes a small public API:

- `archive.rs`: `detect_format()`, `extract_cbz()`, `extract_cbr()`, `pack_cbz()`, `output_path()`
- `crop.rs`: `crop_image()`, `process_page()`, `CropConfig`
- `error.rs`: `AppError` enum, `Result<T>` type alias

### Border Detection Algorithm
1. Sample 4 corner pixels → average them → this is the border color
2. Scan top-to-bottom: find first row containing a pixel that differs from border color by > tolerance
3. Scan bottom-to-top: find last row (then +1)
4. Scan left-to-right within [top, bottom): find first column
5. Scan right-to-left within [top, bottom): find last column (then +1)
6. Crop image to the computed bounding box

### Error Handling
- `AppError` enum with `From` impls for `std::io::Error`, `zip::result::ZipError`, `image::ImageError`
- Custom variants for unsupported formats and extraction failures
- `Result<T>` alias = `Result<T, AppError>`

### CBR Handling
CBR (RAR) extraction shells out to `7z.exe` (must be on PATH). This avoids Rust-native RAR library complications. If `7z` is not available, a clear error message tells the user to install 7-Zip.

## Component Relationships
```
main()
  └─ process_file()
       ├─ archive::detect_format()
       ├─ archive::extract_cbz() or extract_cbr()
       ├─ crop::process_page()  ← for each page
       │    ├─ image::load_from_memory()
       │    ├─ crop::crop_image()
       │    │    ├─ detect_border_color()
       │    │    ├─ find_crop_bounds()
       │    │    └─ GenericImageView::crop_imm()
       │    └─ re-encode (JPEG or PNG)
       └─ archive::pack_cbz()
```

## Data Flow
```
File on disk → archive::detect_format()
  → archive::extract_cbz() / extract_cbr() → Vec<PageEntry>
  → for each PageEntry: crop::process_page() → Vec<PageCropResult>
  → archive::pack_cbz() → output .cbz file