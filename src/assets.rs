#[allow(dead_code)]
pub const FAVICON_ICO: &[u8] = include_bytes!("../assets/favicon.ico");
pub const FAVICON_PNG: &[u8] = include_bytes!("../assets/favicon.png");
pub const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

pub const FONT_ROBOTO_REGULAR: &[u8] = include_bytes!("../assets/fonts/Roboto-Regular.ttf");
pub const FONT_ROBOTO_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Roboto-Medium.ttf");
pub const FONT_ROBOTO_BOLD: &[u8] = include_bytes!("../assets/fonts/Roboto-Bold.ttf");

pub const MOUSE_NJ07_PNG: &[u8] = include_bytes!("../assets/products/mouse_nj07.png");
pub const MOUSE_NJ08_PNG: &[u8] = include_bytes!("../assets/products/mouse_nj08.png");
pub const MOUSE_NJ07_MC_PRO_PNG: &[u8] = include_bytes!("../assets/products/nj07mcpro.png");
pub const MOUSE_NJ08_MC_PRO_PNG: &[u8] = include_bytes!("../assets/products/nj08mcpro.png");

pub const SVG_ARROW_LEFT: &[u8] = include_bytes!("../assets/svgs/arrow-left.svg");
pub const SVG_MODE_USB: &[u8] = include_bytes!("../assets/svgs/mode_usb.svg");
pub const SVG_MODE_DONGLE: &[u8] = include_bytes!("../assets/svgs/mode_dongle.svg");
pub const SVG_ICON_ERROR: &[u8] = include_bytes!("../assets/svgs/icon_error.svg");

pub fn mouse_image_bytes(product_name: &str) -> (&'static str, &'static [u8]) {
    if product_name.contains("NJ07 MC PRO") {
        ("bytes://nj07mcpro.png", MOUSE_NJ07_MC_PRO_PNG)
    } else if product_name.contains("NJ08 MC PRO") {
        ("bytes://nj08mcpro.png", MOUSE_NJ08_MC_PRO_PNG)
    } else if product_name.contains("NJ07") {
        ("bytes://mouse_nj07.png", MOUSE_NJ07_PNG)
    } else if product_name.contains("NJ08") {
        ("bytes://mouse_nj08.png", MOUSE_NJ08_PNG)
    } else {
        ("bytes://mouse_nj07.png", MOUSE_NJ07_PNG)
    }
}
