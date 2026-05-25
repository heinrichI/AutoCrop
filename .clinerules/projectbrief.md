# Project Brief — AutoCrop

## Core Goal
Build a Rust console application for Windows that auto-crops comic book archive files (CBR/CBZ) by removing uniform-color borders from all page images, and saves the result as a new CBZ archive with `_cropped` suffix.

## Key Requirements
- Accept `.cbz` and `.cbr` files via drag-and-drop or command-line arguments
- Extract all images from the archive
- Detect and remove uniform-color borders (any solid color — white, black, grey, etc.)
- Re-pack cropped images into a `.cbz` (ZIP) archive alongside the original file
- Single self-contained Windows executable
- Written in Rust, compiled for Windows

## Non-Goals
- GUI beyond command-line / drag-and-drop
- RAR output (only CBZ output)
- Batch processing beyond multiple files as arguments
- Configurable per-file settings (uses fixed tolerance of 10/255)