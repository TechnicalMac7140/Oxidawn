//! Clavier PS/2 : lit les codes touches et les traduit en caractères.
//!
//! QEMU simule un clavier PS/2 standard. Chaque touche envoie un code
//! ("scancode") sur le port 0x60. On lit ces codes un par un (polling).

use x86_64::instructions::port::Port;

const DATA: u16 = 0x60; // code de la dernière touche
const STATUS: u16 = 0x64; // bit 0 = un code est prêt à être lu

pub struct Keyboard {
    data: Port<u8>,
    status: Port<u8>,
    shift: bool,    // la touche Maj est-elle enfoncée ?
    extended: bool, // le prochain code appartient à une touche spéciale
}

impl Keyboard {
    pub fn new() -> Self {
        Keyboard {
            data: Port::new(DATA),
            status: Port::new(STATUS),
            shift: false,
            extended: false,
        }
    }

    /// Renvoie un caractère si une touche a été tapée, sinon `None`.
    pub fn poll(&mut self) -> Option<char> {
        // unsafe : on lit deux ports d'E/S du contrôleur clavier.
        // Lire le port de données retire seulement la touche de la file.
        let code = unsafe {
            if self.status.read() & 1 == 0 {
                return None; // aucune touche en attente
            }
            self.data.read()
        };

        // 0xE0 annonce une touche spéciale (flèches...). On ignore la suivante.
        if code == 0xE0 {
            self.extended = true;
            return None;
        }
        if self.extended {
            self.extended = false;
            return None;
        }

        // Bit 7 = 1 : la touche est relâchée (on ne produit pas de caractère).
        if code & 0x80 != 0 {
            if code == 0xAA || code == 0xB6 {
                self.shift = false; // relâchement de Maj gauche ou droite
            }
            return None;
        }

        match code {
            0x2A | 0x36 => {
                self.shift = true; // appui sur Maj gauche ou droite
                None
            }
            _ => self.to_char(code),
        }
    }

    /// Traduit un code touche (set 1) en caractère, selon la touche Maj.
    fn to_char(&self, code: u8) -> Option<char> {
        let (normal, shifted) = match code {
            // Chiffres 1..0
            0x02..=0x0B => {
                let i = (code - 0x02) as usize;
                const NORMAL: [char; 10] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];
                const SHIFTED: [char; 10] = ['!', '@', '#', '$', '%', '^', '&', '*', '(', ')'];
                (NORMAL[i], SHIFTED[i])
            }
            // Lettres a..l
            0x1E..=0x26 => {
                const KEYS: [char; 9] = ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l'];
                let c = KEYS[(code - 0x1E) as usize];
                (c, c.to_ascii_uppercase())
            }
            // Lettres z..m
            0x2C..=0x32 => {
                const KEYS: [char; 7] = ['z', 'x', 'c', 'v', 'b', 'n', 'm'];
                let c = KEYS[(code - 0x2C) as usize];
                (c, c.to_ascii_uppercase())
            }
            // Lettres q..p
            0x10..=0x19 => {
                const KEYS: [char; 10] = ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'];
                let c = KEYS[(code - 0x10) as usize];
                (c, c.to_ascii_uppercase())
            }
            // Autres touches utiles
            0x39 => (' ', ' '),
            0x1C => ('\n', '\n'),
            0x0E => ('\x08', '\x08'), // Retour arrière
            0x0C => ('-', '_'),
            0x0D => ('=', '+'),
            0x1A => ('[', '{'),
            0x1B => (']', '}'),
            0x27 => (';', ':'),
            0x28 => ('\'', '"'),
            0x29 => ('`', '~'),
            0x2B => ('\\', '|'),
            0x33 => (',', '<'),
            0x34 => ('.', '>'),
            0x35 => ('/', '?'),
            _ => return None, // touche non gérée
        };
        Some(if self.shift { shifted } else { normal })
    }
}
