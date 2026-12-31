//! Écriture de texte sur l'écran graphique (framebuffer) fourni par le BIOS.

use bootloader_api::info::{FrameBuffer, PixelFormat};
use font8x8::{BASIC_FONTS, LATIN_FONTS, UnicodeFonts};

pub const SCALE: usize = 4; // chaque pixel de la police devient 4x4 pixels
pub const ORIGIN: usize = 40; // marge en haut à gauche
pub const LINE_HEIGHT: usize = 8 * SCALE + 8; // hauteur d'une ligne + espace

/// Efface l'écran en noir, puis écrit `text` en blanc en haut à gauche.
pub fn draw_text(framebuffer: &mut FrameBuffer, text: &str) {
    clear(framebuffer);
    let mut pen_x = ORIGIN;
    for ch in text.chars() {
        draw_char(framebuffer, pen_x, ORIGIN, ch);
        pen_x += 8 * SCALE;
    }
}

/// Remplit tout l'écran en noir.
pub fn clear(framebuffer: &mut FrameBuffer) {
    let info = framebuffer.info();
    if !matches!(info.pixel_format, PixelFormat::Rgb | PixelFormat::Bgr) {
        return; // format inconnu : on n'écrit rien (le port série suffit)
    }
    let buffer = framebuffer.buffer_mut();
    // Noir = 0 sur tous les canaux, quel que soit l'ordre R/V/B.
    buffer.fill(0);
}

/// Dessine un caractère (lettre blanche sur fond noir) à la position (x, y)
/// en pixels, depuis le coin haut-gauche. Un espace efface donc le caractère.
pub fn draw_char(framebuffer: &mut FrameBuffer, x: usize, y: usize, ch: char) {
    let info = framebuffer.info();
    let (width, height) = (info.width, info.height);
    let stride = info.stride;
    let bpp = info.bytes_per_pixel;
    if !matches!(info.pixel_format, PixelFormat::Rgb | PixelFormat::Bgr) {
        return;
    }

    let buffer = framebuffer.buffer_mut();
    // BASIC_FONTS : lettres et chiffres usuels ; LATIN_FONTS : lettres
    // accentuées (é, è, ç, à, ù...). Sinon le caractère reste vide.
    let glyph = BASIC_FONTS
        .get(ch)
        .or_else(|| LATIN_FONTS.get(ch))
        .unwrap_or([0; 8]);
    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..8 {
            // Un bit à 1 = pixel allumé (blanc). Sinon on écrit du noir.
            let value = if bits & (1 << col) != 0 { 0xFF } else { 0x00 };
            let pixel = [value, value, value, 0];
            for dy in 0..SCALE {
                for dx in 0..SCALE {
                    let px = x + col * SCALE + dx;
                    let py = y + row * SCALE + dy;
                    if px < width && py < height {
                        let offset = (py * stride + px) * bpp;
                        buffer[offset..offset + bpp].copy_from_slice(&pixel[..bpp]);
                    }
                }
            }
        }
    }
}
