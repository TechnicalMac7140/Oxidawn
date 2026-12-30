//! Petit shell : on tape une commande, le noyau la lit et répond.
//!
//! Commandes : `aide`, `efface`, `memoire`, `echo <texte>`, `temps`.
//! La ligne tapée est gardée dans une `String` : elle vit dans le tas.

use crate::screen::{self, LINE_HEIGHT, ORIGIN, SCALE};
use crate::serial::Serial;
use alloc::format;
use alloc::string::String;
use bootloader_api::info::{FrameBuffer, MemoryRegion, MemoryRegionKind};
use core::fmt::Write;

pub struct Shell {
    serial: Serial,
    line: String,   // la ligne en cours de frappe
    pen_x: usize,   // position d'écriture à l'écran (en pixels)
    pen_y: usize,
    usable_bytes: u64, // RAM libre au démarrage, pour la commande `memoire`
    usable_zones: usize,
}

impl Shell {
    /// Prépare le shell, compte la RAM libre et affiche le premier `> `.
    pub fn new(
        serial: Serial,
        memory_map: &[MemoryRegion],
        mut fb: Option<&mut FrameBuffer>,
        first_line_y: usize,
    ) -> Self {
        let mut usable_bytes = 0;
        let mut usable_zones = 0;
        for region in memory_map {
            if region.kind == MemoryRegionKind::Usable {
                usable_bytes += region.end - region.start;
                usable_zones += 1;
            }
        }

        let mut shell = Shell {
            serial,
            line: String::new(),
            pen_x: ORIGIN,
            pen_y: first_line_y,
            usable_bytes,
            usable_zones,
        };
        shell.prompt(fb.as_deref_mut());
        shell
    }

    /// Gère une touche tapée : l'ajoute à la ligne, ou exécute si Entrée.
    pub fn handle_key(&mut self, ch: char, mut fb: Option<&mut FrameBuffer>) {
        match ch {
            '\n' => {
                let _ = writeln!(self.serial);
                if let Some(f) = fb.as_deref_mut() {
                    self.new_line(f);
                }
                let line = core::mem::take(&mut self.line);
                self.run(line.trim(), fb.as_deref_mut());
                self.prompt(fb.as_deref_mut());
            }
            '\x08' => {
                // Retour arrière : on enlève le dernier caractère s'il existe.
                if self.line.pop().is_some() {
                    let _ = write!(self.serial, "\x08 \x08");
                    if let Some(f) = fb.as_deref_mut() {
                        self.pen_x -= 8 * SCALE;
                        screen::draw_char(f, self.pen_x, self.pen_y, ' ');
                    }
                }
            }
            ch if ch >= ' ' => {
                // Caractère visible : on l'ajoute à la ligne et on l'affiche.
                self.line.push(ch);
                let _ = write!(self.serial, "{ch}");
                if let Some(f) = fb.as_deref_mut() {
                    screen::draw_char(f, self.pen_x, self.pen_y, ch);
                    self.pen_x += 8 * SCALE;
                }
            }
            _ => {} // autres caractères : ignorés
        }
    }

    /// Exécute une commande : le premier mot est le nom, le reste est l'argument.
    fn run(&mut self, command: &str, mut fb: Option<&mut FrameBuffer>) {
        let (name, argument) = match command.split_once(' ') {
            Some((name, rest)) => (name, rest.trim()),
            None => (command, ""),
        };

        match name {
            "" => {} // ligne vide : rien à faire
            "aide" => self.say(fb.as_deref_mut(), "Commandes : aide, efface, memoire, echo <texte>, temps"),
            "efface" => {
                if let Some(f) = fb.as_deref_mut() {
                    screen::clear(f);
                    self.pen_x = ORIGIN;
                    self.pen_y = ORIGIN;
                }
            }
            "memoire" => {
                // `format!` crée une String : elle est rangée dans le tas.
                let message = format!(
                    "RAM utilisable : {} Mio ({} zones libres)",
                    self.usable_bytes / 1024 / 1024,
                    self.usable_zones
                );
                self.say(fb.as_deref_mut(), &message);
            }
            "echo" => self.say(fb.as_deref_mut(), argument),
            "temps" => {
                let message = format!(
                    "En marche depuis {} s ({} ticks)",
                    crate::timer::seconds(),
                    crate::timer::ticks()
                );
                self.say(fb.as_deref_mut(), &message);
            }
            _ => self.say(fb.as_deref_mut(), "Commande inconnue : tape aide."),
        }
    }

    /// Affiche `text` sur le port série et à l'écran, puis passe à la ligne.
    fn say(&mut self, mut fb: Option<&mut FrameBuffer>, text: &str) {
        let _ = writeln!(self.serial, "{text}");
        if let Some(f) = fb.as_deref_mut() {
            for ch in text.chars() {
                screen::draw_char(f, self.pen_x, self.pen_y, ch);
                self.pen_x += 8 * SCALE;
            }
            self.new_line(f);
        }
    }

    /// Affiche l'invite `> ` et place le curseur juste après.
    fn prompt(&mut self, mut fb: Option<&mut FrameBuffer>) {
        let _ = write!(self.serial, "> ");
        if let Some(f) = fb.as_deref_mut() {
            for ch in ['>', ' '] {
                screen::draw_char(f, self.pen_x, self.pen_y, ch);
                self.pen_x += 8 * SCALE;
            }
        }
    }

    /// Passe à la ligne suivante ; si l'écran est plein, l'efface.
    fn new_line(&mut self, f: &mut FrameBuffer) {
        self.pen_x = ORIGIN;
        self.pen_y += LINE_HEIGHT;
        if self.pen_y + 8 * SCALE > f.info().height {
            screen::clear(f);
            self.pen_y = ORIGIN;
        }
    }
}
