# metamon

A fast favicon generator CLI tool for generating web-ready favicon sets from PNG, JPG, or SVG images.

## Features

- Accepts PNG, JPG, and SVG input images
- Generates standard web favicon set (16x16, 32x32, 48x48, 180x180, 192x192, 512x512)
- Creates ICO bundle with multiple sizes (16, 32, 48px)
- Outputs HTML snippet with link tags for easy integration
- High-quality image resizing using Lanczos3 filter
- SVG support with high-fidelity rasterization

## Installation

```bash
cargo install --path .
```

Or build from source:

```bash
cargo build --release
```

## Usage

```bash
metamon <INPUT> [OUTPUT_DIR] [OPTIONS]
```

### Arguments

| Argument | Description | Default |
|----------|-------------|---------|
| `<INPUT>` | Input image file (PNG, JPG, SVG) | Required |
| `[OUTPUT_DIR]` | Output directory | `./favicons` |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-s, --sizes <SIZES>` | Sizes to generate (comma-separated) | `16,32,48,180,192,512` |
| `--html` | Generate HTML snippet with link tags | - |
| `--base-url <URL>` | Base URL for HTML snippet | `/` |
| `--overwrite` | Overwrite existing files | - |
| `-v, --verbose` | Enable verbose output | - |
| `-h, --help` | Print help | - |
| `-V, --version` | Print version | - |

### Examples

Basic usage:

```bash
metamon logo.png
```

Specify output directory:

```bash
metamon logo.svg ./public/icons
```

Generate with HTML snippet:

```bash
metamon logo.png --html --base-url /assets/icons/
```

Generate specific sizes only:

```bash
metamon logo.jpg -s 16,32,48
```

Verbose output:

```bash
metamon logo.svg ./favicons --html -v
```

## Output

Running `metamon logo.png --html` generates:

```
favicons/
├── favicon.ico              # ICO with 16, 32, 48px
├── favicon-16x16.png
├── favicon-32x32.png
├── favicon-48x48.png
├── apple-touch-icon.png     # 180x180
├── android-chrome-192x192.png
├── android-chrome-512x512.png
└── favicon.html             # HTML snippet
```

### HTML Snippet

The generated `favicon.html` contains:

```html
<link rel="icon" type="image/x-icon" href="/favicon.ico">
<link rel="icon" type="image/png" sizes="16x16" href="/favicon-16x16.png">
<link rel="icon" type="image/png" sizes="32x32" href="/favicon-32x32.png">
<link rel="icon" type="image/png" sizes="48x48" href="/favicon-48x48.png">
<link rel="apple-touch-icon" sizes="180x180" href="/apple-touch-icon.png">
<link rel="icon" type="image/png" sizes="192x192" href="/android-chrome-192x192.png">
<link rel="icon" type="image/png" sizes="512x512" href="/android-chrome-512x512.png">
```

## License

MIT
