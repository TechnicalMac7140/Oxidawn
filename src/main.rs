use std::process::Command;

fn main() {
    // Chemin de l'image disque, rempli par build.rs.
    let bios_path = env!("BIOS_PATH");
    // Option --headless : pas de fenêtre, tout se passe dans le terminal.
    let headless = std::env::args().any(|arg| arg == "--headless");

    let mut qemu = Command::new("qemu-system-x86_64");
    // On démarre notre image disque.
    qemu.arg("-drive").arg(format!("format=raw,file={bios_path}"));
    // La sortie série du noyau arrive dans notre terminal.
    qemu.arg("-serial").arg("stdio");
    // Ce périphérique permet au noyau de demander l'arrêt de QEMU.
    qemu.arg("-device").arg("isa-debug-exit,iobase=0xf4,iosize=0x04");
    if headless {
        qemu.arg("-display").arg("none");
    }

    let status = qemu.status().expect("impossible de lancer qemu-system-x86_64");
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
}
