//! Petit noyau x86_64 : affiche "Bonjour" sur l'écran et sur le port série.
#![no_std] // pas de bibliothèque standard : on est sur du matériel nu
#![no_main] // pas de main Rust : le chargeur d'amorçage appelle kernel_main

use bootloader_api::{BootInfo, entry_point};
use core::fmt::Write;
use core::panic::PanicInfo;

mod screen;
mod serial;

// Le chargeur d'amorçage appelle cette fonction avec les infos de démarrage.
entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    let mut serial = serial::Serial::new();

    // 1. Écran graphique : on écrit "Bonjour" si un framebuffer existe.
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        screen::draw_text(framebuffer, "Bonjour");
    }

    // 2. Port série : le même message, lisible dans le terminal.
    let _ = writeln!(serial, "Bonjour");
    let _ = writeln!(serial, "Le noyau tourne dans QEMU. Ferme QEMU pour arrêter.");

    // 3. On attend, sans consommer tout le processeur.
    loop {
        x86_64::instructions::hlt();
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
