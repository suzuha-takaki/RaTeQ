use image::{DynamicImage, ImageBuffer, Rgba};
pub use rateq_core::{export_png, export_svg, png};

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
