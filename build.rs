use std::path::PathBuf;

fn main() {
    // Cargo fournit le chemin du noyau compilé et un dossier de sortie.
    let kernel = PathBuf::from(std::env::var_os("CARGO_BIN_FILE_KERNEL_kernel").unwrap());
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());

    // On crée une image disque amorçable (BIOS) qui contient notre noyau.
    let bios_path = out_dir.join("bios.img");
    bootloader::BiosBoot::new(&kernel)
        .create_disk_image(&bios_path)
        .unwrap();

    // On transmet le chemin de l'image au lanceur (src/main.rs).
    println!("cargo:rustc-env=BIOS_PATH={}", bios_path.display());
}
