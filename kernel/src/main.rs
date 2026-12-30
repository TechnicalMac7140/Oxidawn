//! Petit noyau x86_64 : affiche "Bonjour", puis recopie les touches tapées
//! sur l'écran et sur le port série.
#![no_std] // pas de bibliothèque standard : on est sur du matériel nu
#![no_main] // pas de main Rust : le chargeur d'amorçage appelle kernel_main

use bootloader_api::{BootInfo, entry_point};
use core::fmt::Write;
use core::panic::PanicInfo;
use screen::{LINE_HEIGHT, ORIGIN, SCALE};

mod keyboard;
mod memory;
mod screen;
mod serial;

// Le chargeur d'amorçage appelle cette fonction avec les infos de démarrage.
entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    let mut serial = serial::Serial::new();
    let mut keyboard = keyboard::Keyboard::new();

    // 1. Écran graphique : on écrit "Bonjour" si un framebuffer existe.
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        screen::draw_text(framebuffer, "Bonjour");
    }

    // 2. Port série : le même message, lisible dans le terminal.
    let _ = writeln!(serial, "Bonjour");

    // 2b. Carte mémoire : quelles zones de RAM sont libres ?
    memory::print_map(&boot_info.memory_regions, &mut serial);

    let _ = writeln!(serial, "Tape au clavier dans la fenêtre QEMU.");

    // Position d'écriture de la saisie, une ligne sous "Bonjour".
    let mut pen_x = ORIGIN;
    let mut pen_y = ORIGIN + LINE_HEIGHT;

    // 3. Boucle principale : on lit le clavier et on recopie chaque caractère.
    loop {
        let Some(ch) = keyboard.poll() else {
            continue; // pas de nouvelle touche
        };

        // Écho dans le terminal, par le port série.
        let _ = write!(serial, "{ch}");

        // Écho sur l'écran graphique, si présent.
        let Some(framebuffer) = boot_info.framebuffer.as_mut() else {
            continue;
        };
        match ch {
            '\n' => {
                // Retour à la ligne : on revient au début de la ligne suivante.
                pen_x = ORIGIN;
                pen_y += LINE_HEIGHT;
            }
            '\x08' => {
                // Retour arrière : on efface le caractère précédent (un espace).
                if pen_x >= ORIGIN + 8 * SCALE {
                    pen_x -= 8 * SCALE;
                    screen::draw_char(framebuffer, pen_x, pen_y, ' ');
                }
            }
            _ => {
                screen::draw_char(framebuffer, pen_x, pen_y, ch);
                pen_x += 8 * SCALE;
            }
        }
    }
}

// Appelé si le noyau plante : on écrit l'erreur sur le port série.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut serial = serial::Serial::new();
    let _ = writeln!(serial, "PANIC: {info}");
    loop {
        x86_64::instructions::hlt();
    }
}
