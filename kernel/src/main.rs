//! Petit noyau x86_64 : affiche "Bonjour", recopie les touches tapées,
//! montre la carte mémoire et utilise un petit tas.
#![no_std] // pas de bibliothèque standard : on est sur du matériel nu
#![no_main] // pas de main Rust : le chargeur d'amorçage appelle kernel_main
#![feature(alloc_error_handler)] // gestion d'une allocation ratée (nightly)

extern crate alloc; // la caisse `alloc` (Vec, String...) sans le système

use bootloader_api::config::Mapping;
use bootloader_api::{BootInfo, BootloaderConfig, entry_point};
use core::alloc::Layout;
use core::fmt::Write;
use core::panic::PanicInfo;
use screen::{LINE_HEIGHT, ORIGIN, SCALE};

mod keyboard;
mod memory;
mod screen;
mod serial;

// Configuration du chargeur : on lui demande de rendre toute la RAM
// accessible (adresses physiques + décalage), pour pouvoir utiliser le tas.
static CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

// Le chargeur d'amorçage appelle cette fonction avec les infos de démarrage.
entry_point!(kernel_main, config = &CONFIG);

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

    // 2c. Tas : on prend 1 Mio dans la plus grande zone libre, puis on teste.
    match boot_info.physical_memory_offset.into_option() {
        Some(offset) => match memory::init_heap(&boot_info.memory_regions, offset) {
            Ok((addr, size)) => {
                let _ = writeln!(
                    serial,
                    "Tas : {} Kio à l'adresse virtuelle 0x{:x}",
                    size / 1024,
                    addr
                );
                memory::test_heap(&mut serial);
            }
            Err(()) => {
                let _ = writeln!(serial, "Tas : aucune zone libre trouvée");
            }
        },
        None => {
            let _ = writeln!(serial, "Tas : pas de décalage mémoire (config)");
        }
    }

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

// Appelé si une allocation échoue (tas plein) : on prévient et on s'arrête.
#[alloc_error_handler]
fn alloc_error(layout: Layout) -> ! {
    let mut serial = serial::Serial::new();
    let _ = writeln!(
        serial,
        "Erreur : mémoire insuffisante ({} octets demandés)",
        layout.size()
    );
    loop {
        x86_64::instructions::hlt();
    }
}
