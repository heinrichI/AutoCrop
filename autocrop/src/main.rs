mod archive;
mod crop;
mod error;
mod gui;

use std::path::Path;
use std::process;

use error::Result;
use crop::CropConfig;

pub fn process_file(path: &Path, config: &CropConfig) -> Result<()> {
    let format = archive::detect_format(path)?;

    println!("  Detected format: {:?}", format);

    // Extract pages
    let pages = match format {
        archive::ArchiveFormat::Cbz => archive::extract_cbz(path)?,
        archive::ArchiveFormat::Cbr => archive::extract_cbr(path)?,
    };

    if pages.is_empty() {
        println!("  No image pages found in the archive.");
        return Ok(());
    }

    println!("  Found {} pages. Cropping...", pages.len());

    // Crop each page
    let mut cropped_pages = Vec::with_capacity(pages.len());
    for (i, page) in pages.into_iter().enumerate() {
        print!("\r    Processing page {}/{}...", i + 1, cropped_pages.len() + 1);
        use std::io::{Write, stdout};
        stdout().flush().ok();

        let result = crop::process_page(&page.filename, page.data, config)?;
        cropped_pages.push(result);
    }
    println!("\r    Processed {}/{} pages.", cropped_pages.len(), cropped_pages.len());

    // Write output archive
    let output = archive::output_path(path);
    println!("  Writing output: {}", output.display());
    archive::pack_cbz(cropped_pages, &output)?;

    println!("  Done!");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        // No CLI args → open the drag-and-drop GUI window
        gui::run_gui();
    }

    let config = CropConfig::default();

    let mut success_count = 0;
    let mut fail_count = 0;

    for arg in args.iter().skip(1) {
        let path = Path::new(arg);
        if !path.exists() {
            eprintln!("Error: file not found: {arg}");
            fail_count += 1;
            continue;
        }

        println!("Processing: {}", path.display());
        match process_file(path, &config) {
            Ok(()) => success_count += 1,
            Err(e) => {
                eprintln!("  Error: {e}");
                fail_count += 1;
            }
        }
    }

    println!(
        "\nSummary: {success_count} succeeded, {fail_count} failed."
    );

    if fail_count > 0 {
        process::exit(1);
    }
}