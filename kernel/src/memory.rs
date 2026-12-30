//! Carte mémoire : liste des zones de RAM donnée par le chargeur d'amorçage.
//!
//! On ne lit que des données. On ne réserve et on ne modifie rien encore.

use bootloader_api::info::{MemoryRegion, MemoryRegionKind};
use core::fmt::Write;

/// Affiche chaque zone de la carte mémoire sur le port série,
/// puis le total de RAM libre (`Usable`).
pub fn print_map(memory_map: &[MemoryRegion], serial: &mut impl Write) {
    let _ = writeln!(serial, "Carte mémoire :");
    let mut total_usable: u64 = 0;

    for region in memory_map {
        let size_kib = (region.end - region.start) / 1024;
        let name = match region.kind {
            MemoryRegionKind::Usable => "libre",
            MemoryRegionKind::Bootloader => "bootloader",
            MemoryRegionKind::UnknownBios(_) => "réservé (BIOS)",
            MemoryRegionKind::UnknownUefi(_) => "réservé (UEFI)",
            _ => "autre", // type ajouté par une future version du chargeur
        };
        let _ = writeln!(
            serial,
            "  0x{:08x} - 0x{:08x}  {:>8} Kio  {}",
            region.start, region.end, size_kib, name
        );
        if region.kind == MemoryRegionKind::Usable {
            total_usable += region.end - region.start;
        }
    }

    let _ = writeln!(
        serial,
        "RAM utilisable : {} Kio ({} Mio)",
        total_usable / 1024,
        total_usable / 1024 / 1024
    );
}
