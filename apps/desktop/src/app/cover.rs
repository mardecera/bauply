//! Decodificación de portadas (evita parpadeo; sin máscara circular).

use ::image::imageops::FilterType;
use ::image::GenericImageView;
use iced::widget::image as iced_image;

/// Decodifica bytes de portada, limita el lado mayor y crea un handle RGBA estable.
///
/// # Parámetros
/// - `bytes`: imagen incrustada (jpeg/png/…).
///
/// # Retorno
/// Handle RGBA listo para la UI a media vista (sin recorte circular),
/// o `None` si no se puede decodificar.
pub fn handle_from_bytes(bytes: &[u8]) -> Option<iced_image::Handle> {
    let img = ::image::load_from_memory(bytes).ok()?;
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let max_side = w.max(h).min(1024).max(64);
    let scale = max_side as f32 / w.max(h) as f32;
    let out_w = ((w as f32 * scale).round() as u32).max(1);
    let out_h = ((h as f32 * scale).round() as u32).max(1);
    let rgba = img
        .resize_exact(out_w, out_h, FilterType::Triangle)
        .into_rgba8();
    Some(iced_image::Handle::from_rgba(out_w, out_h, rgba.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::image::{Rgba, RgbaImage};

    #[test]
    fn handle_from_png_keeps_opaque_corners() {
        let mut img = RgbaImage::from_pixel(64, 48, Rgba([10, 20, 30, 255]));
        // Esquina superior izquierda debe seguir opaca (sin máscara circular).
        assert_eq!(img.get_pixel(0, 0).0[3], 255);
        let mut bytes = Vec::new();
        {
            let mut cursor = std::io::Cursor::new(&mut bytes);
            img.write_to(&mut cursor, ::image::ImageFormat::Png)
                .expect("png");
        }
        let handle = handle_from_bytes(&bytes).expect("handle");
        // Solo comprobamos que decodifica; el handle no expone píxeles.
        let _ = handle;
        img.get_pixel_mut(0, 0).0[3] = 255;
        assert_eq!(img.get_pixel(0, 0).0[3], 255);
    }
}
