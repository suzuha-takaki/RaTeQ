use image::{DynamicImage, ImageBuffer, Rgba};
use ratex_layout::{layout, to_display_list, validate_layout, LayoutOptions};
use ratex_parser::parser::parse;
use ratex_render::{render_to_png, RenderOptions};
use ratex_svg::{render_to_svg, SvgOptions};
use ratex_types::color::Color;

pub fn png(source: &str) -> Result<Vec<u8>, String> {
    png_at_scale(source, 1.0)
}

fn png_at_scale(source: &str, scale: f32) -> Result<Vec<u8>, String> {
    let tree = layout(
        &parse(source).map_err(|e| e.to_string())?,
        &LayoutOptions::default().with_color(Color::BLACK),
    );
    validate_layout(&tree)?;
    render_to_png(
        &to_display_list(&tree),
        &RenderOptions {
            font_size: 32.0,
            padding: 8.0,
            background_color: Color::new(0.0, 0.0, 0.0, 0.0),
            font_dir: String::new(),
            device_pixel_ratio: scale,
        },
    )
}

pub fn export_png(source: &str) -> Result<Vec<u8>, String> {
    png_at_scale(source, 2.0)
}

pub fn export_svg(source: &str) -> Result<Vec<u8>, String> {
    let tree = layout(
        &parse(source).map_err(|e| e.to_string())?,
        &LayoutOptions::default().with_color(Color::BLACK),
    );
    validate_layout(&tree)?;
    Ok(render_to_svg(
        &to_display_list(&tree),
        &SvgOptions {
            font_size: 32.0,
            padding: 8.0,
            embed_glyphs: true,
            ..Default::default()
        },
    )
    .into_bytes())
}

pub fn white_image(png: &[u8]) -> Result<DynamicImage, String> {
    let img = image::load_from_memory(png)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let mut white = ImageBuffer::from_pixel(img.width(), img.height(), Rgba([255, 255, 255, 255]));
    image::imageops::overlay(&mut white, &img, 0, 0);
    Ok(DynamicImage::ImageRgba8(white))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_and_rejects_invalid_math() {
        assert!(white_image(&png(r"\frac{1}{2}").unwrap()).is_ok());
        assert!(png(r"\notarealcommand{x}").is_err());
    }
}
