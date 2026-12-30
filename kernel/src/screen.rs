//! Écriture de texte sur l'écran graphique (framebuffer) fourni par le BIOS.

use bootloader_api::info::{FrameBuffer, PixelFormat};
use font8x8::{BASIC_FONTS, UnicodeFonts};

const SCALE: usize = 4; // chaque pixel de la police devient 4x4 pixels
const ORIGIN: usize = 40; // marge en haut à gauche

/// Efface l'écran en noir, puis écrit `text` en blanc.
pub fn draw_text(framebuffer: &mut FrameBuffer, text: &str) {
    let info = framebuffer.info();
    let (width, height) = (info.width, info.height);
    let stride = info.stride;
    let bpp = info.bytes_per_pixel;

    // Couleur d'un pixel : blanc ou noir selon le format (RVB ou BRV).
    // Le blanc est identique dans les deux formats : 255 sur chaque canal.
    let pixel = |white: bool| -> [u8; 4] {
        let value = if white { 0xFF } else { 0x00 };
        [value, value, value, 0]
    };
    if !matches!(info.pixel_format, PixelFormat::Rgb | PixelFormat::Bgr) {
        return; // format inconnu : on n'écrit rien (le port série suffit)
    }

    let buffer = framebuffer.buffer_mut();
    // On efface d'abord tout l'écran.
    for y in 0..height {
        for x in 0..width {
            let offset = (y * stride + x) * bpp;
            buffer[offset..offset + bpp].copy_from_slice(&pixel(false)[..bpp]);
        }
    }

    // Puis on dessine chaque caractère, pixel par pixel.
    let mut pen_x = ORIGIN;
    for ch in text.chars() {
        let glyph = BASIC_FONTS.get(ch).unwrap_or([0; 8]);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..8 {
                if bits & (1 << col) == 0 {
                    continue; // pixel éteint
                }
                for dy in 0..SCALE {
                    for dx in 0..SCALE {
                        let x = pen_x + col * SCALE + dx;
                        let y = ORIGIN + row * SCALE + dy;
                        if x < width && y < height {
                            let offset = (y * stride + x) * bpp;
                            buffer[offset..offset + bpp].copy_from_slice(&pixel(true)[..bpp]);
                        }
                    }
                }
            }
        }
        pen_x += 8 * SCALE;
    }
}
