pub mod encoding;
pub mod image;
pub mod markdown;

use crate::error::Result;

pub use image::ImageConverter;
pub use markdown::MarkdownConverter;
pub use encoding::EncodingConverter;

pub trait Converter {
    fn convert(&self, input: &std::path::Path, output: &std::path::Path) -> Result<()>;
}

pub fn detect_image_format(path: &std::path::Path) -> Option<crate::cli::ImageFormat> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(crate::cli::ImageFormat::from_extension)
}

pub fn detect_markdown_format(path: &std::path::Path) -> Option<crate::cli::MarkdownOutputFormat> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(|ext| match ext.to_lowercase().as_str() {
            "html" | "htm" => Some(crate::cli::MarkdownOutputFormat::Html),
            "pdf" => Some(crate::cli::MarkdownOutputFormat::Pdf),
            _ => None,
        })
}