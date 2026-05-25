# Active Context — AutoCrop

## Current Work
The initial implementation is complete and tested. The tool can:
- Extract images from CBZ (ZIP) archives
- Crop uniform-color borders (white, black, grey tested)
- Re-pack as CBZ with `_cropped` suffix
- Handle CBR files via 7z.exe

## Recent Changes
- Created Rust project with modules: main.rs, archive.rs, crop.rs, error.rs
- Implemented border detection by corner sampling + inward scan
- Added CBZ read/write via `zip` crate
- Added CBR support via shelling out to `7z.exe`
- Added natural sort for page ordering
- Built release binary (2.95 MB, stripped)
- Tested with synthetic CBZ containing white/black/grey borders — cropping works correctly

## Next Steps
- [x] Project scaffolded and dependencies added
- [x] Core cropping logic implemented
- [x] Archive extraction/packing implemented
- [x] CLI interface implemented
- [x] Build succeeds with no errors
- [x] Tested with test CBZ archive
- [ ] No pending development tasks

## Active Decisions
- **CBR strategy:** Shell out to `7z.exe` rather than using `unrar` or `sevenz-rust` crates — avoids native library compilation issues on Windows, and 7-Zip is commonly installed
- **Fixed tolerance of 10:** Works well for typical scanner/gutter borders; avoids false positives for content near border color
- **JPEG re-encode at quality 95:** Preserves close-to-original quality while still reducing file size
- **No config file:** Tool intentionally stays simple — single tolerance value works for 99% of cases

## Considerations for Future
- Could add a tolerance command-line flag if users need to adjust
- Could add multi-threaded page processing for speed on large archives
- Could add RAR output if user demand exists (would need proprietary encoder)
- Could bundle 7z.exe or use a pure-Rust RAR reader for self-contained CBR support