use std::fmt;
use std::io;

#[derive(Debug)]
pub enum ConversionError {
    Io(io::Error),
    Image(image::ImageError),
    Encoding(&'static str),
    Markdown(String),
    UnsupportedFormat(String),
    MissingDependency(String),
    InvalidInput(String),
    InvalidOutput(String),
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConversionError::Io(e) => write!(f, "I/O error: {e}"),
            ConversionError::Image(e) => write!(f, "Image error: {e}"),
            ConversionError::Encoding(e) => write!(f, "Encoding error: {e}"),
            ConversionError::Markdown(e) => write!(f, "Markdown error: {e}"),
            ConversionError::UnsupportedFormat(msg) => write!(f, "Unsupported format: {msg}"),
            ConversionError::MissingDependency(msg) => write!(f, "Missing dependency: {msg}"),
            ConversionError::InvalidInput(msg) => write!(f, "Invalid input: {msg}"),
            ConversionError::InvalidOutput(msg) => write!(f, "Invalid output: {msg}"),
        }
    }
}

impl std::error::Error for ConversionError {}

impl From<io::Error> for ConversionError {
    fn from(err: io::Error) -> Self {
        ConversionError::Io(err)
    }
}

impl From<image::ImageError> for ConversionError {
    fn from(err: image::ImageError) -> Self {
        ConversionError::Image(err)
    }
}

pub type Result<T> = std::result::Result<T, ConversionError>;