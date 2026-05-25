# Product Context — AutoCrop

## Why This Project Exists
Comic book archives (CBR/CBZ) often contain page scans with uneven or excessive borders — white gutters, black margins, grey scanner edges. Manually cropping hundreds of pages is tedious. This tool automates the process.

## Problems It Solves
- Removes empty borders from comic pages in batch
- Handles both CBZ (ZIP) and CBR (RAR) archive formats
- Works with any solid border color (white, black, grey, etc.)
- Outputs CBZ archives compatible with any comic reader
- Simple drag-and-drop workflow — no complex setup

## How It Should Work
1. User drags `.cbz` or `.cbr` files onto the executable (or passes them as CLI arguments)
2. For each file, the program:
   - Detects the archive format
   - Extracts all images in memory
   - For each image: samples corners to determine border color, then scans inward to find crop bounds
   - Re-encodes cropped images (JPEG for JPEG sources at quality 95, PNG otherwise)
   - Writes a new CBZ file alongside the original with `_cropped` suffix
3. Prints per-file summary and overall success/failure count

## User Experience Goals
- Zero configuration — just drag and drop
- Fast processing (multi-page archives handled in seconds)
- Clear error messages when files are unsupported or missing
- No file corruption — preserves page order and original filenames inside archive