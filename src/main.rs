use anyhow::Result;
use clap::Parser;
use metamon::{
    cli::Args,
    core::{generator::GeneratorConfig, FaviconGenerator},
    error::MetamonError,
};
use std::process::ExitCode;
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    init_logging(args.verbose);

    // Validate input file
    if !args.input.exists() {
        return Err(MetamonError::InputNotFound {
            path: args.input.display().to_string(),
        }
        .into());
    }

    // Create generator config
    let config = GeneratorConfig::new(args.sizes, args.html, args.base_url, args.overwrite);

    // Run generator
    let generator = FaviconGenerator::new(config);
    generator.generate(&args.input, &args.output_dir)?;

    Ok(())
}

fn init_logging(verbose: bool) {
    let filter = if verbose {
        EnvFilter::new("metamon=debug")
    } else {
        EnvFilter::new("metamon=info")
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}
