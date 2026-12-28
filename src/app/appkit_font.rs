//! Inter for native AppKit controls, registered only for this process.

use std::path::Path;
use std::sync::OnceLock;

use objc2::rc::Retained;
use objc2_app_kit::{
    NSFont, NSFontWeightMedium, NSFontWeightRegular, NSFontWeightSemibold,
};
use objc2_core_foundation::{CGFloat, CFURL};
use objc2_core_text::{CTFontManagerRegisterFontsForURL, CTFontManagerScope};
use objc2_foundation::NSBundle;

use crate::util::ns;

#[derive(Clone, Copy)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
}

/// Register the embedded family once, then resolve it by its PostScript name.
/// The source-tree fallback keeps tests and `cargo run` working outside a bundle.
fn register() {
    static REGISTER: OnceLock<()> = OnceLock::new();
    REGISTER.get_or_init(|| {
        for file in ["Inter-Regular", "Inter-Medium", "Inter-SemiBold"] {
            let bundled = NSBundle::mainBundle().URLForResource_withExtension_subdirectory(
                Some(&ns(file)),
                Some(&ns("ttf")),
                Some(&ns("Fonts")),
            );
            if let Some(url) = bundled {
                let url: &CFURL = url.as_ref();
                // SAFETY: the URL is a valid file URL and the error pointer is null.
                // Process scope never changes the user's persistent font registration.
                unsafe {
                    CTFontManagerRegisterFontsForURL(url, CTFontManagerScope::Process, std::ptr::null_mut());
                }
                continue;
            }
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/fonts")
                .join(format!("{file}.ttf"));
            if let Some(url) = CFURL::from_file_path(path) {
                // SAFETY: as above; this is only the local development fallback.
                unsafe {
                    CTFontManagerRegisterFontsForURL(&url, CTFontManagerScope::Process, std::ptr::null_mut());
                }
            }
        }
    });
}

pub fn font(size: CGFloat, weight: Weight) -> Retained<NSFont> {
    register();
    let (name, fallback) = match weight {
        Weight::Regular => ("Inter-Regular", unsafe { NSFontWeightRegular }),
        Weight::Medium => ("Inter-Medium", unsafe { NSFontWeightMedium }),
        Weight::SemiBold => ("Inter-SemiBold", unsafe { NSFontWeightSemibold }),
    };
    NSFont::fontWithName_size(&ns(name), size).unwrap_or_else(|| {
        // SAFETY: plain AppKit font-weight constant, used only if registration failed.
        NSFont::systemFontOfSize_weight(size, fallback)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_inter_resolves_for_appkit() {
        let font = font(13.0, Weight::Regular);
        assert_eq!(font.fontName().to_string(), "Inter-Regular");
    }
}
