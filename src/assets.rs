#[allow(dead_code)]
pub const FAVICON_ICO: &[u8] = include_bytes!("../assets/favicon.ico");
pub const FAVICON_PNG: &[u8] = include_bytes!("../assets/favicon.png");
pub const LOGO_DARK_PNG: &[u8] = include_bytes!("../assets/logo_dark.png");
pub const LOGO_LIGHT_PNG: &[u8] = include_bytes!("../assets/logo_light.png");
pub const LOGO_HQ_NATURAL_SIZE: (f32, f32) = (493.0, 70.0);
#[allow(dead_code)]
pub const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
#[allow(dead_code)]
pub const LOGO_NATURAL_SIZE: (f32, f32) = (114.0, 47.0);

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

pub fn mouse_image_natural_size(product_name: &str) -> (f32, f32) {
    if product_name.contains("NJ07 MC PRO") {
        (583.0, 1114.0)
    } else if product_name.contains("NJ08 MC PRO") {
        (678.0, 1275.0)
    } else if product_name.contains("NJ07") {
        (282.0, 553.0)
    } else if product_name.contains("NJ08") {
        (282.0, 544.0)
    } else {
        (282.0, 553.0)
    }
}
