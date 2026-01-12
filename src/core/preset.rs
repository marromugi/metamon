#[derive(Debug, Clone, Copy)]
pub enum FaviconPurpose {
    Standard,
    AppleTouch,
    AndroidChrome,
}

#[derive(Debug, Clone)]
pub struct FaviconSize {
    pub width: u32,
    pub height: u32,
    pub name: &'static str,
    pub purpose: FaviconPurpose,
}

impl FaviconSize {
    pub const fn new(size: u32, name: &'static str, purpose: FaviconPurpose) -> Self {
        Self {
            width: size,
            height: size,
            name,
            purpose,
        }
    }
}

pub const DEFAULT_SIZES: &[FaviconSize] = &[
    FaviconSize::new(16, "favicon-16x16", FaviconPurpose::Standard),
    FaviconSize::new(32, "favicon-32x32", FaviconPurpose::Standard),
    FaviconSize::new(48, "favicon-48x48", FaviconPurpose::Standard),
    FaviconSize::new(180, "apple-touch-icon", FaviconPurpose::AppleTouch),
    FaviconSize::new(192, "android-chrome-192x192", FaviconPurpose::AndroidChrome),
    FaviconSize::new(512, "android-chrome-512x512", FaviconPurpose::AndroidChrome),
];

pub const ICO_SIZES: &[u32] = &[16, 32, 48];
