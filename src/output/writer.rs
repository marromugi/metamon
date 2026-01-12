use crate::error::{MetamonError, Result};
use image::DynamicImage;
use std::fs;
use std::path::Path;

pub struct OutputWriter {
    overwrite: bool,
}

impl OutputWriter {
    pub fn new(overwrite: bool) -> Self {
        Self { overwrite }
    }

    pub fn ensure_dir(&self, path: &Path) -> Result<()> {
        if !path.exists() {
            fs::create_dir_all(path).map_err(|_| MetamonError::OutputDirError {
                path: path.display().to_string(),
            })?;
        }
        Ok(())
    }

    pub fn write_png(&self, image: &DynamicImage, path: &Path) -> Result<()> {
        if !self.overwrite && path.exists() {
            tracing::warn!("Skipping existing file: {}", path.display());
            return Ok(());
        }

        image.save(path).map_err(|e| MetamonError::WriteError {
            path: format!("{}: {}", path.display(), e),
        })?;

        tracing::info!("Written: {}", path.display());
        Ok(())
    }

    pub fn write_bytes(&self, data: &[u8], path: &Path) -> Result<()> {
        if !self.overwrite && path.exists() {
            tracing::warn!("Skipping existing file: {}", path.display());
            return Ok(());
        }

        fs::write(path, data).map_err(|_| MetamonError::WriteError {
            path: path.display().to_string(),
        })?;

        tracing::info!("Written: {}", path.display());
        Ok(())
    }

    pub fn write_text(&self, content: &str, path: &Path) -> Result<()> {
        if !self.overwrite && path.exists() {
            tracing::warn!("Skipping existing file: {}", path.display());
            return Ok(());
        }

        fs::write(path, content).map_err(|_| MetamonError::WriteError {
            path: path.display().to_string(),
        })?;

        tracing::info!("Written: {}", path.display());
        Ok(())
    }
}
