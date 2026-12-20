mod names;
pub use names::generated_stem;

use ratex_layout::{layout, to_display_list, validate_layout, LayoutOptions};
use ratex_parser::parser::parse;
#[cfg(feature = "png")]
use ratex_render::{render_to_png, RenderOptions};
use ratex_svg::{render_to_svg, SvgOptions};
use ratex_types::color::Color;

const FONT_SIZE: f64 = 32.0;
const PADDING: f64 = 8.0;

fn display_list(source: &str, color: Color) -> Result<ratex_types::DisplayList, String> {
    let tree = layout(
        &parse(source).map_err(|e| e.to_string())?,
        &LayoutOptions::default().with_color(color),
    );
    validate_layout(&tree)?;
    Ok(to_display_list(&tree))
}

#[cfg(feature = "png")]
pub fn png(source: &str) -> Result<Vec<u8>, String> {
    png_at_scale(source, 1.0)
}

#[cfg(feature = "png")]
fn png_at_scale(source: &str, scale: f32) -> Result<Vec<u8>, String> {
    let list = display_list(source, Color::BLACK)?;
    render_to_png(
        &list,
        &RenderOptions {
            font_size: FONT_SIZE as f32,
            padding: PADDING as f32,
            background_color: Color::new(0.0, 0.0, 0.0, 0.0),
            font_dir: String::new(),
            device_pixel_ratio: scale,
        },
    )
}

#[cfg(feature = "png")]
pub fn export_png(source: &str) -> Result<Vec<u8>, String> {
    png_at_scale(source, 2.0)
}

pub fn export_svg(source: &str) -> Result<Vec<u8>, String> {
    svg_with_style(source, FONT_SIZE, PADDING, "#000000")
}

/// Render with a custom font size, padding in pixels and a hexadecimal foreground.
pub fn svg_with_style(
    source: &str,
    font_size: f64,
    padding: f64,
    foreground: &str,
) -> Result<Vec<u8>, String> {
    if !font_size.is_finite() || font_size <= 0.0 || !padding.is_finite() || padding < 0.0 {
        return Err("Invalid font size or padding".into());
    }
    if !foreground.is_ascii() {
        return Err("Invalid foreground color".into());
    }
    let color = Color::from_hex(foreground).ok_or("Invalid foreground color")?;
    let list = display_list(source, color)?;
    Ok(render_to_svg(
        &list,
        &SvgOptions {
            font_size,
            padding,
            embed_glyphs: true,
            ..Default::default()
        },
    )
    .into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn math_uses_embedded_outlines() {
        let svg = String::from_utf8(export_svg(r"\frac{1}{2}").unwrap()).unwrap();
        assert!(svg.contains("<path"));
        assert!(!svg.contains("<text"));
        assert!(export_svg(r"\notarealcommand{x}").is_err());
    }
}
