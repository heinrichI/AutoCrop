use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{AppError, Result};
use crate::crop::PageCropResult;

/// Supported input archive formats
#[derive(Debug)]
pub enum ArchiveFormat {
    Cbz,
    Cbr,
}

/// A single page extracted from the archive
pub struct PageEntry {
    pub filename: String,
    pub data: Vec<u8>,
}

/// Detect archive format by file extension (case-insensitive)
pub fn detect_format(path: &Path) -> Result<ArchiveFormat> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "cbz" | "zip" => Ok(ArchiveFormat::Cbz),
        "cbr" | "rar" => Ok(ArchiveFormat::Cbr),
        _ => Err(AppError::UnsupportedFormat(format!(
            "Unknown archive extension: .{ext}. Expected .cbz or .cbr"
        ))),
    }
}

/// Check if a filename has an image extension
fn is_image_file(filename: &str) -> bool {
    let low = filename.to_lowercase();
    low.ends_with(".jpg")
        || low.ends_with(".jpeg")
        || low.ends_with(".png")
        || low.ends_with(".webp")
        || low.ends_with(".gif")
        || low.ends_with(".bmp")
}

/// Extract pages from a CBZ (ZIP) archive
pub fn extract_cbz(path: &Path) -> Result<Vec<PageEntry>> {
    let file = File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let mut entries: Vec<PageEntry> = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let filename = entry.name().to_string();

        if !is_image_file(&filename) {
            continue;
        }

        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;

        entries.push(PageEntry { filename, data });
    }

    // Sort by filename for natural page order
    entries.sort_by(|a, b| natural_sort_key(&a.filename).cmp(&natural_sort_key(&b.filename)));

    Ok(entries)
}

/// Try to run 7z using a list of candidate commands/paths.
/// Returns Ok(exit_status) if executed (even if exit code != 0), or Err if executable not found.
fn run_7z_with_candidates(path: &Path, out_dir: &Path) -> std::io::Result<std::process::ExitStatus> {
    let mut candidates: Vec<String> = Vec::new();
    candidates.push("7z".to_string()); // rely on PATH
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(format!("{}\\7-Zip\\7z.exe", pf));
    }
    if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
        candidates.push(format!("{}\\7-Zip\\7z.exe", pf86));
    }
    candidates.push(r"C:\Program Files\7-Zip\7z.exe".to_string());
    candidates.push(r"C:\Program Files (x86)\7-Zip\7z.exe".to_string());

    for cand in candidates.iter() {
        let res = Command::new(cand)
            .arg("x")
            .arg(path)
            .arg(format!("-o{}", out_dir.display()))
            .arg("-y")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if res.is_ok() {
            return res;
        }
    }

    // If none succeeded to start, return last error as NotFound
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "7z not found in PATH or common locations",
    ))
}

/// Extract pages from a CBR (RAR) archive by using 7z.exe (searched in PATH and common locations)
pub fn extract_cbr(path: &Path) -> Result<Vec<PageEntry>> {
    let output_dir = tempfile::tempdir()?;
    let output_path = output_dir.path();

    let status = run_7z_with_candidates(path, output_path).map_err(|e| {
        AppError::ExtractionFailed(format!(
            "Failed to run 7z: {}. Make sure 7-Zip is installed and 7z.exe is accessible (e.g. C:\\Program Files\\7-Zip\\7z.exe).",
            e
        ))
    })?;

    if !status.success() {
        return Err(AppError::ExtractionFailed(format!(
            "7z failed with exit code {:?}",
            status.code()
        )));
    }

    // Collect extracted image files
    let mut entries = Vec::new();
    collect_images(&output_path, &mut entries, &output_path)?;

    // Sort by filename
    entries.sort_by(|a, b| natural_sort_key(&a.filename).cmp(&natural_sort_key(&b.filename)));

    Ok(entries)
}

/// Recursively collect image files from a directory
fn collect_images(dir: &Path, entries: &mut Vec<PageEntry>, base: &Path) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            collect_images(&path, entries, base)?;
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if is_image_file(name) {
                let data = std::fs::read(&path)?;
                // Use the relative path as filename
                let rel = path
                    .strip_prefix(base)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                entries.push(PageEntry {
                    filename: rel,
                    data,
                });
            }
        }
    }
    Ok(())
}

/// Pack cropped pages into a CBZ (ZIP) archive
pub fn pack_cbz(pages: Vec<PageCropResult>, dest: &Path) -> Result<()> {
    let file = File::create(dest)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);

    for page in &pages {
        zip.start_file(&page.filename, options)?;
        std::io::Write::write_all(&mut zip, &page.data)?;
    }

    zip.finish()?;
    Ok(())
}

/// Generate a filename for the output archive
pub fn output_path(input: &Path) -> PathBuf {
    let parent = input.parent().unwrap_or(Path::new("."));
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    parent.join(format!("{}_cropped.cbz", stem))
}

/// Simple natural sort key: pad numeric sequences with leading zeros
/// so "page10" > "page2" in string sort.
fn natural_sort_key(filename: &str) -> String {
    let mut result = String::new();
    let mut digits = String::new();

    for ch in filename.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            if !digits.is_empty() {
                // Pad with zeros to 10 digits for natural sort
                result.push_str(&format!("{:0>10}", digits));
                digits.clear();
            }
            result.push(ch);
        }
    }
    if !digits.is_empty() {
        result.push_str(&format!("{:0>10}", digits));
    }

    result
}