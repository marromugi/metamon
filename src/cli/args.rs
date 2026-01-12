use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "metamon")]
#[command(about = "A fast favicon generator CLI tool")]
#[command(version, long_about = None)]
pub struct Args {
    /// Input image file (PNG, JPG, SVG)
    pub input: PathBuf,

    /// Output directory
    #[arg(default_value = "./favicons")]
    pub output_dir: PathBuf,

    /// Sizes to generate (comma-separated, e.g., 16,32,48)
    #[arg(short, long, value_delimiter = ',')]
    pub sizes: Option<Vec<u32>>,

    /// Generate HTML snippet with link tags
    #[arg(long)]
    pub html: bool,

    /// Base URL for HTML snippet
    #[arg(long, default_value = "/")]
    pub base_url: String,

    /// Overwrite existing files
    #[arg(long)]
    pub overwrite: bool,

    /// Enable verbose output
    #[arg(short, long)]
    pub verbose: bool,
}
