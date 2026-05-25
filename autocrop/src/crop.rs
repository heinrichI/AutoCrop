use std::io::Cursor;

use image::{DynamicImage, GenericImageView, Pixel, Rgba};
use image::ExtendedColorType;

use crate::error::{AppError, Result};

/// Crop configuration
#[derive(Clone, Copy)]
pub struct CropConfig {
    /// Maximum per-channel difference to consider a pixel matching the border color
    pub tolerance: u8,
}

impl Default for CropConfig {
    fn default() -> Self {
        Self { tolerance: 10 }
    }
}

/// Check if a pixel matches the border color within tolerance
fn pixel_matches_border(pixel: Rgba<u8>, border: Rgba<u8>, tolerance: u8) -> bool {
    let channels = pixel.channels();
    let border_channels = border.channels();

    // Only check first 3 channels (RGB) — alpha can vary
    for i in 0..3 {
        let diff = if channels[i] > border_channels[i] {
            channels[i] - border_channels[i]
        } else {
            border_channels[i] - channels[i]
        };
        if diff > tolerance {
            return false;
        }
    }
    true
}

/// Detect the border color by sampling the four corners of the image.
/// Returns the color that appears most consistently (average of all corners).
fn detect_border_color(img: &DynamicImage) -> Rgba<u8> {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return Rgba([255, 255, 255, 255]); // fallback for empty images
    }

    let corners = [
        img.get_pixel(0, 0),
        img.get_pixel(w - 1, 0),
        img.get_pixel(0, h - 1),
        img.get_pixel(w - 1, h - 1),
    ];

    // Average the corner pixels
    let mut r_sum: u32 = 0;
    let mut g_sum: u32 = 0;
    let mut b_sum: u32 = 0;

    for pixel in &corners {
        let ch = pixel.channels();
        r_sum += ch[0] as u32;
        g_sum += ch[1] as u32;
        b_sum += ch[2] as u32;
    }

    let count = corners.len() as u32;
    Rgba([
        (r_sum / count) as u8,
        (g_sum / count) as u8,
        (b_sum / count) as u8,
        255,
    ])
}

/// Find crop bounds by scanning inward from each edge.
/// Returns (x, y, width, height).
fn find_crop_bounds(
    img: &DynamicImage,
    border: Rgba<u8>,
    tolerance: u8,
) -> (u32, u32, u32, u32) {
    let (w, h) = img.dimensions();

    if w < 3 || h < 3 {
        return (0, 0, w, h);
    }

    // Scan from top
    let mut top = 0u32;
    for y in 0..h {
        let mut all_border = true;
        for x in 0..w {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            top = y;
            break;
        }
    }

    // Scan from bottom
    let mut bottom = h;
    for y in (0..h).rev() {
        let mut all_border = true;
        for x in 0..w {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            bottom = y + 1;
            break;
        }
    }

    // Scan from left
    let mut left = 0u32;
    for x in 0..w {
        let mut all_border = true;
        for y in top..bottom {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            left = x;
            break;
        }
    }

    // Scan from right
    let mut right = w;
    for x in (0..w).rev() {
        let mut all_border = true;
        for y in top..bottom {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            right = x + 1;
            break;
        }
    }

    let crop_w = right.saturating_sub(left);
    let crop_h = bottom.saturating_sub(top);

    if crop_w == 0 || crop_h == 0 {
        // If everything is border, return the original dimensions
        return (0, 0, w, h);
    }

    (left, top, crop_w, crop_h)
}

/// Crop a single image, removing uniform-color borders.
pub fn crop_image(img: DynamicImage, config: &CropConfig) -> DynamicImage {
    let border = detect_border_color(&img);
    let (x, y, w, h) = find_crop_bounds(&img, border, config.tolerance);
    img.crop_imm(x, y, w, h)
}

/// Determine if an image format uses lossy compression (JPEG)
fn is_lossy_format(data: &[u8]) -> bool {
    data.starts_with(&[0xFF, 0xD8, 0xFF]) // JPEG magic bytes
}

/// Process a single page: decode → crop → re-encode
pub fn process_page(
    filename: &str,
    data: Vec<u8>,
    config: &CropConfig,
) -> Result<PageCropResult> {
    let img = image::load_from_memory(&data).map_err(|e| {
        AppError::RecompressFailed(format!("Failed to decode {filename}: {e}"))
    })?;

    let cropped = crop_image(img, config);

    // Determine output format based on input
    let is_jpeg = is_lossy_format(&data);
    let mut output_data: Vec<u8> = Vec::new();

    if is_jpeg {
        // Re-encode as JPEG quality 95
        let mut cursor = Cursor::new(&mut output_data);
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, 95);
        let rgb = cropped.to_rgb8();
        let (w, h) = rgb.dimensions();
        encoder
            .encode(&rgb, w, h, ExtendedColorType::Rgb8)
            .map_err(|e| {
                AppError::RecompressFailed(format!("Failed to encode {filename}: {e}"))
            })?;
    } else {
        // Re-encode as PNG by default
        let mut cursor = Cursor::new(&mut output_data);
        cropped
            .write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| {
                AppError::RecompressFailed(format!("Failed to encode {filename}: {e}"))
            })?;
    }

    Ok(PageCropResult {
        filename: filename.to_string(),
        data: output_data,
    })
}

/// Result of cropping a single page
pub struct PageCropResult {
    pub filename: String,
    pub data: Vec<u8>,
}