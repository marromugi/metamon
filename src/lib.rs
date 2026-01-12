pub mod cli;
pub mod core;
pub mod error;
pub mod image;
pub mod output;

pub use cli::Args;
pub use core::FaviconGenerator;
pub use error::{MetamonError, Result};
