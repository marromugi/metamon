use crate::error::{MetamonError, Result};
use ico::{IconDir, IconDirEntry, IconImage, ResourceType};
use image::DynamicImage;

pub struct IcoBuilder;

impl IcoBuilder {
    pub fn new() -> Self {
        Self
    }

    pub fn build(&self, images: &[(u32, DynamicImage)]) -> Result<Vec<u8>> {
        let mut icon_dir = IconDir::new(ResourceType::Icon);

        for (size, image) in images {
            let entry = self.create_entry(image, *size)?;
            icon_dir.add_entry(entry);
        }

        let mut output = Vec::new();
        icon_dir
            .write(&mut output)
            .map_err(|e| MetamonError::IcoError {
                reason: e.to_string(),
            })?;

        Ok(output)
    }

    fn create_entry(&self, image: &DynamicImage, size: u32) -> Result<IconDirEntry> {
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();

        let icon_image = IconImage::from_rgba_data(width, height, rgba.into_raw());

        IconDirEntry::encode(&icon_image).map_err(|e| MetamonError::IcoError {
            reason: format!("Failed to encode icon entry for {}x{}: {}", size, size, e),
        })
    }
}

impl Default for IcoBuilder {
    fn default() -> Self {
        Self::new()
    }
}
