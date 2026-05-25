# Progress — AutoCrop

## What Works
- ✅ CBZ (ZIP) reading — extracts all images, skips non-image files
- ✅ CBR (RAR) reading via 7z.exe shell-out
- ✅ Border color detection (averaging 4 corners)
- ✅ Border scanning (top/bottom/left/right) with configurable tolerance
- ✅ Image cropping (via `image::DynamicImage::crop_imm`)
- ✅ JPEG re-encoding at quality 95 for JPEG sources
- ✅ PNG re-encoding for non-JPEG sources
- ✅ CBZ (ZIP) packing with stored compression
- ✅ Natural filename sorting for page order
- ✅ Output path generation (`_cropped.cbz` alongside input)
- ✅ Multiple file processing (all args processed sequentially)
- ✅ Clear error messages for missing files, unsupported formats, and missing 7z
- ✅ Command-line and drag-and-drop usage
- ✅ Windows compilation (release binary ~3 MB)
- ✅ Tested with synthetic 3-page CBZ (white/black/grey borders)

## What's Left to Build
- Nothing — initial implementation is complete

## Current Status
The application is feature-complete for v1. It accepts `.cbz` and `.cbr` files, crops uniform-color borders from all pages, and outputs `.cbz` archives.

## Known Issues
- CBR support requires 7-Zip to be installed on the system (`7z.exe` on PATH)
- Non-JPEG images are always converted to PNG, which may increase file size
- Border tolerance is hardcoded at 10 — cannot be adjusted without recompilation

## Evolution of Decisions
- Started with `sevenz-rust` for RAR in plan, switched to `7z.exe` to avoid native library compilation complexity
- Dropped `thiserror` derive macros — implemented `Display` and `Error` manually for simplicity (fewer dependencies)
- Added `tempfile` crate for CBR extraction temporary directory