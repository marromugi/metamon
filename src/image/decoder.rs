use crate::error::{MetamonError, Result};
use image::DynamicImage;
use std::path::Path;

pub struct ImageDecoder;

impl ImageDecoder {
    pub fn new() -> Self {
        Self
    }

    pub fn decode(&self, path: &Path) -> Result<DecodedImage> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase());

        match ext.as_deref() {
            Some("png") | Some("jpg") | Some("jpeg") => {
                let img = self.decode_raster(path)?;
                Ok(DecodedImage::Raster(img))
            }
            Some("svg") => {
                let svg = self.load_svg(path)?;
                Ok(DecodedImage::Vector(svg))
            }
            Some(other) => Err(MetamonError::UnsupportedFormat {
                format: other.to_string(),
            }),
            None => Err(MetamonError::UnsupportedFormat {
                format: "unknown".to_string(),
            }),
        }
    }

    fn decode_raster(&self, path: &Path) -> Result<DynamicImage> {
        image::open(path).map_err(|e| MetamonError::DecodeError {
            reason: e.to_string(),
        })
    }

    fn load_svg(&self, path: &Path) -> Result<SvgDocument> {
        let svg_data = std::fs::read(path)?;
        let options = usvg::Options::default();
        let tree = usvg::Tree::from_data(&svg_data, &options).map_err(|e| {
            MetamonError::SvgParseError {
                reason: e.to_string(),
            }
        })?;
        Ok(SvgDocument { tree })
    }
}

impl Default for ImageDecoder {
    fn default() -> Self {
        Self::new()
    }
}

pub enum DecodedImage {
    Raster(DynamicImage),
    Vector(SvgDocument),
}

impl DecodedImage {
    pub fn render_to_size(&self, size: u32) -> Result<DynamicImage> {
        match self {
            DecodedImage::Raster(img) => Ok(img.clone()),
            DecodedImage::Vector(svg) => svg.render(size),
        }
    }
}

pub struct SvgDocument {
    tree: usvg::Tree,
}

impl SvgDocument {
    pub fn render(&self, size: u32) -> Result<DynamicImage> {
        let tree_size = self.tree.size();
        let scale = size as f32 / tree_size.width().max(tree_size.height());

        let mut pixmap =
            tiny_skia::Pixmap::new(size, size).ok_or_else(|| MetamonError::EncodeError {
                reason: "Failed to create pixmap".to_string(),
            })?;

        let transform = tiny_skia::Transform::from_scale(scale, scale);

        resvg::render(&self.tree, transform, &mut pixmap.as_mut());

        let rgba_image = image::RgbaImage::from_raw(size, size, pixmap.take()).ok_or_else(|| {
            MetamonError::EncodeError {
                reason: "Failed to convert pixmap to image".to_string(),
            }
        })?;

        Ok(DynamicImage::ImageRgba8(rgba_image))
    }
}
