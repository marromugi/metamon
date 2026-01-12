use thiserror::Error;

#[derive(Error, Debug)]
pub enum MetamonError {
    #[error("Input file not found: {path}")]
    InputNotFound { path: String },

    #[error("Unsupported image format: {format}")]
    UnsupportedFormat { format: String },

    #[error("Failed to decode image: {reason}")]
    DecodeError { reason: String },

    #[error("Failed to encode image: {reason}")]
    EncodeError { reason: String },

    #[error("Failed to parse SVG: {reason}")]
    SvgParseError { reason: String },

    #[error("Failed to create output directory: {path}")]
    OutputDirError { path: String },

    #[error("Failed to write file: {path}")]
    WriteError { path: String },

    #[error("Invalid size: {size}")]
    InvalidSize { size: u32 },

    #[error("Failed to generate ICO file: {reason}")]
    IcoError { reason: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Image processing error: {0}")]
    Image(#[from] image::ImageError),
}

pub type Result<T> = std::result::Result<T, MetamonError>;
