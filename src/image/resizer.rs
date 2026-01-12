use image::{imageops::FilterType, DynamicImage};

pub struct ImageResizer {
    filter: FilterType,
}

impl ImageResizer {
    pub fn new() -> Self {
        Self {
            filter: FilterType::Lanczos3,
        }
    }

    pub fn resize(&self, image: &DynamicImage, width: u32, height: u32) -> DynamicImage {
        image.resize_exact(width, height, self.filter)
    }

    pub fn resize_square(&self, image: &DynamicImage, size: u32) -> DynamicImage {
        self.resize(image, size, size)
    }
}

impl Default for ImageResizer {
    fn default() -> Self {
        Self::new()
    }
}
