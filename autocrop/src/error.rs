use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Io(std::io::Error),
    Zip(zip::result::ZipError),
    Image(image::ImageError),
    UnsupportedFormat(String),
    ExtractionFailed(String),
    RecompressFailed(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O error: {e}"),
            AppError::Zip(e) => write!(f, "ZIP error: {e}"),
            AppError::Image(e) => write!(f, "Image error: {e}"),
            AppError::UnsupportedFormat(s) => write!(f, "Unsupported format: {s}"),
            AppError::ExtractionFailed(s) => write!(f, "Extraction failed: {s}"),
            AppError::RecompressFailed(s) => write!(f, "Re-compression failed: {s}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            AppError::Zip(e) => Some(e),
            AppError::Image(e) => Some(e),
            AppError::UnsupportedFormat(_) => None,
            AppError::ExtractionFailed(_) => None,
            AppError::RecompressFailed(_) => None,
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

impl From<zip::result::ZipError> for AppError {
    fn from(e: zip::result::ZipError) -> Self {
        AppError::Zip(e)
    }
}

impl From<image::ImageError> for AppError {
    fn from(e: image::ImageError) -> Self {
        AppError::Image(e)
    }
}

pub type Result<T> = std::result::Result<T, AppError>;