use crate::core::{FaviconPurpose, FaviconSize};

pub struct HtmlSnippetGenerator {
    base_url: String,
}

impl HtmlSnippetGenerator {
    pub fn new(base_url: &str) -> Self {
        let base_url = if base_url.ends_with('/') {
            base_url.to_string()
        } else {
            format!("{}/", base_url)
        };
        Self { base_url }
    }

    pub fn generate(&self, sizes: &[FaviconSize]) -> String {
        let mut lines = Vec::new();

        // ICO favicon
        lines.push(format!(
            r#"<link rel="icon" type="image/x-icon" href="{}favicon.ico">"#,
            self.base_url
        ));

        // PNG favicons by purpose
        for size in sizes {
            let line = self.generate_link_tag(size);
            lines.push(line);
        }

        lines.join("\n")
    }

    fn generate_link_tag(&self, size: &FaviconSize) -> String {
        match size.purpose {
            FaviconPurpose::Standard => {
                format!(
                    r#"<link rel="icon" type="image/png" sizes="{}x{}" href="{}{}.png">"#,
                    size.width, size.height, self.base_url, size.name
                )
            }
            FaviconPurpose::AppleTouch => {
                format!(
                    r#"<link rel="apple-touch-icon" sizes="{}x{}" href="{}{}.png">"#,
                    size.width, size.height, self.base_url, size.name
                )
            }
            FaviconPurpose::AndroidChrome => {
                format!(
                    r#"<link rel="icon" type="image/png" sizes="{}x{}" href="{}{}.png">"#,
                    size.width, size.height, self.base_url, size.name
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_url_trailing_slash() {
        let generator = HtmlSnippetGenerator::new("/assets");
        assert_eq!(generator.base_url, "/assets/");

        let generator2 = HtmlSnippetGenerator::new("/assets/");
        assert_eq!(generator2.base_url, "/assets/");
    }
}
