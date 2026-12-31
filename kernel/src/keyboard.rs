//! Clavier PS/2 : reçoit les codes touches par interruption et les traduit
//! en caractères (disposition AZERTY française).
//!
//! Une touche appuie → le contrôleur clavier envoie un scancode sur le port
//! 0x60 et déclenche l'interruption 33 (IRQ1 du PIC). Le gestionnaire range
//! le code dans une petite file ; `poll()` la vide et traduit le code.

use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use x86_64::instructions::port::Port;

const DATA: u16 = 0x60; // code de la dernière touche
const PIC1_CMD: u16 = 0x20; // port de commande du PIC1 (pour l'EOI)

// File d'attente circulaire entre l'interruption (qui remplit) et le noyau
// (qui vide). L'interruption écrit HEAD, le noyau écrit TAIL.
const QUEUE_SIZE: usize = 64;
static QUEUE: [AtomicU8; QUEUE_SIZE] = [const { AtomicU8::new(0) }; QUEUE_SIZE];
static HEAD: AtomicUsize = AtomicUsize::new(0); // nombre de codes rangés
static TAIL: AtomicUsize = AtomicUsize::new(0); // nombre de codes lus

/// Gestionnaire de l'interruption 33 (IRQ1) : appelé à chaque touche.
pub extern "x86-interrupt" fn keyboard_interrupt(
    _frame: x86_64::structures::idt::InterruptStackFrame,
) {
    let mut data: Port<u8> = Port::new(DATA);
    // unsafe : lire le port 0x60 retire le scancode du contrôleur clavier.
    // C'est ce qui efface la demande d'interruption.
    let code = unsafe { data.read() };
    push(code);

    // EOI (« fin d'interruption ») : sans ça, le PIC n'envoie plus rien.
    let mut pic1_cmd: Port<u8> = Port::new(PIC1_CMD);
    // unsafe : on écrit un octet dans le port de commande du PIC.
    unsafe { pic1_cmd.write(0x20) };
}

/// Range un scancode dans la file (appelé par l'interruption clavier).
fn push(code: u8) {
    let head = HEAD.load(Ordering::Relaxed);
    let tail = TAIL.load(Ordering::Acquire);
    if head.wrapping_sub(tail) < QUEUE_SIZE {
        QUEUE[head % QUEUE_SIZE].store(code, Ordering::Relaxed);
        // Release : le code est visible avant que HEAD n'avance.
        HEAD.store(head.wrapping_add(1), Ordering::Release);
    }
    // File pleine (64 codes en attente) : la touche est perdue.
}

/// Retire le plus ancien scancode de la file, ou `None` si elle est vide.
fn pop() -> Option<u8> {
    let tail = TAIL.load(Ordering::Relaxed);
    // Acquire : on voit le code écrit avant HEAD.
    let head = HEAD.load(Ordering::Acquire);
    if tail == head {
        return None;
    }
    let code = QUEUE[tail % QUEUE_SIZE].load(Ordering::Relaxed);
    // Release : le code est lu avant que TAIL n'avance.
    TAIL.store(tail.wrapping_add(1), Ordering::Release);
    Some(code)
}

pub struct Keyboard {
    shift: bool,    // la touche Maj est-elle enfoncée ?
    extended: bool, // le prochain code appartient à une touche spéciale
}

impl Keyboard {
    pub fn new() -> Self {
        Keyboard {
            shift: false,
            extended: false,
        }
    }

    /// Renvoie un caractère si une touche a été tapée, sinon `None`.
    pub fn poll(&mut self) -> Option<char> {
        let code = pop()?;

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
    /// Table AZERTY (France) : sans Maj puis avec Maj.
    fn to_char(&self, code: u8) -> Option<char> {
        let (normal, shifted) = match code {
            // Rangée des chiffres : & é " ' ( - è _ ç à ) = (et 1..0 avec Maj)
            0x02 => ('&', '1'),
            0x03 => ('é', '2'),
            0x04 => ('"', '3'),
            0x05 => ('\'', '4'),
            0x06 => ('(', '5'),
            0x07 => ('-', '6'),
            0x08 => ('è', '7'),
            0x09 => ('_', '8'),
            0x0A => ('ç', '9'),
            0x0B => ('à', '0'),
            0x0C => (')', '°'),
            0x0D => ('=', '+'),
            // Première rangée de lettres : a z e r t y u i o p
            0x10..=0x19 => {
                const KEYS: [char; 10] = ['a', 'z', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'];
                let c = KEYS[(code - 0x10) as usize];
                (c, c.to_ascii_uppercase())
            }
            0x1A => ('^', '¨'),
            0x1B => ('$', '£'),
            // Deuxième rangée : q s d f g h j k l m
            0x1E..=0x27 => {
                const KEYS: [char; 10] = ['q', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'm'];
                let c = KEYS[(code - 0x1E) as usize];
                (c, c.to_ascii_uppercase())
            }
            0x28 => ('ù', '%'),
            0x29 => ('²', '~'),
            // Troisième rangée : w x c v b n
            0x2C..=0x31 => {
                const KEYS: [char; 6] = ['w', 'x', 'c', 'v', 'b', 'n'];
                let c = KEYS[(code - 0x2C) as usize];
                (c, c.to_ascii_uppercase())
            }
            0x2B => ('*', 'µ'),
            0x32 => (',', '?'),
            0x33 => (';', '.'),
            0x34 => (':', '/'),
            0x35 => ('!', '§'),
            // Autres touches utiles
            0x39 => (' ', ' '),
            0x1C => ('\n', '\n'),
            0x0E => ('\x08', '\x08'), // Retour arrière
            _ => return None,         // touche non gérée
        };
        Some(if self.shift { shifted } else { normal })
    }
}
