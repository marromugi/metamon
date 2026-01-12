use crate::core::preset::{FaviconSize, DEFAULT_SIZES, ICO_SIZES};
use crate::error::Result;
use crate::image::{decoder::DecodedImage, ImageDecoder, ImageResizer, IcoBuilder};
use crate::output::{HtmlSnippetGenerator, OutputWriter};
use std::path::Path;

pub struct GeneratorConfig {
    pub sizes: Vec<FaviconSize>,
    pub generate_html: bool,
    pub base_url: String,
    pub overwrite: bool,
}

impl GeneratorConfig {
    pub fn new(custom_sizes: Option<Vec<u32>>, generate_html: bool, base_url: String, overwrite: bool) -> Self {
        let sizes = match custom_sizes {
            Some(custom) => DEFAULT_SIZES
                .iter()
                .filter(|s| custom.contains(&s.width))
                .cloned()
                .collect(),
            None => DEFAULT_SIZES.to_vec(),
        };

        Self {
            sizes,
            generate_html,
            base_url,
            overwrite,
        }
    }
}

pub struct FaviconGenerator {
    config: GeneratorConfig,
    decoder: ImageDecoder,
    resizer: ImageResizer,
    ico_builder: IcoBuilder,
}

impl FaviconGenerator {
    pub fn new(config: GeneratorConfig) -> Self {
        Self {
            config,
            decoder: ImageDecoder::new(),
            resizer: ImageResizer::new(),
            ico_builder: IcoBuilder::new(),
        }
    }

    pub fn generate(&self, input: &Path, output_dir: &Path) -> Result<()> {
        let writer = OutputWriter::new(self.config.overwrite);

        // Ensure output directory exists
        writer.ensure_dir(output_dir)?;

        // Decode input image
        tracing::info!("Decoding input image: {}", input.display());
        let decoded = self.decoder.decode(input)?;

        // Generate PNGs for each size
        tracing::info!("Generating favicon images...");
        for size in &self.config.sizes {
            let image = self.render_and_resize(&decoded, size.width)?;
            let output_path = output_dir.join(format!("{}.png", size.name));
            writer.write_png(&image, &output_path)?;
        }

        // Generate ICO file
        tracing::info!("Generating ICO file...");
        let ico_images: Vec<_> = ICO_SIZES
            .iter()
            .map(|&size| {
                let image = self.render_and_resize(&decoded, size)?;
                Ok((size, image))
            })
            .collect::<Result<Vec<_>>>()?;

        let ico_data = self.ico_builder.build(&ico_images)?;
        writer.write_bytes(&ico_data, &output_dir.join("favicon.ico"))?;

        // Generate HTML snippet if requested
        if self.config.generate_html {
            tracing::info!("Generating HTML snippet...");
            let html_gen = HtmlSnippetGenerator::new(&self.config.base_url);
            let html = html_gen.generate(&self.config.sizes);
            writer.write_text(&html, &output_dir.join("favicon.html"))?;
        }

        tracing::info!("Favicon generation complete!");
        Ok(())
    }

    fn render_and_resize(&self, decoded: &DecodedImage, size: u32) -> Result<image::DynamicImage> {
        let base_image = decoded.render_to_size(size)?;
        Ok(self.resizer.resize_square(&base_image, size))
    }
}
