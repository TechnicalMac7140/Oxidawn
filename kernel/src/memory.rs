//! Mémoire : carte mémoire du chargeur, puis un petit tas (heap).
//!
//! Le tas est une zone de RAM libre que le noyau découpe lui-même pour
//! ranger des données (Vec, String...). L'allocateur est une liste chaînée
//! de blocs libres : simple, un peu lente, parfaite pour apprendre.

use alloc::vec::Vec;
use bootloader_api::info::{MemoryRegion, MemoryRegionKind};
use core::fmt::Write;
use linked_list_allocator::LockedHeap;

/// Taille du tas : 1 Mio pris dans la plus grande zone libre.
const HEAP_SIZE: usize = 1024 * 1024;

// L'allocateur global : c'est lui que `Vec::new()` utilise sans le savoir.
// Il est vide au départ et remplit par `init_heap`.
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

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

/// Donne 1 Mio de la plus grande zone libre à l'allocateur.
/// Renvoie (adresse virtuelle du tas, taille en octets), ou `Err` si
/// aucune zone libre n'est trouvée.
pub fn init_heap(
    memory_map: &[MemoryRegion],
    physical_memory_offset: u64,
) -> Result<(u64, usize), ()> {
    // 1. Cherche la plus grande zone « libre ».
    let region = memory_map
        .iter()
        .filter(|r| r.kind == MemoryRegionKind::Usable)
        .max_by_key(|r| r.end - r.start)
        .ok_or(())?;

    // 2. Arrondit le début au multiple de 4096 supérieur (une page).
    let start_phys = (region.start + 4095) & !4095;
    let available = (region.end - start_phys) as usize;
    let size = HEAP_SIZE.min(available);

    // 3. Adresse virtuelle = adresse physique + décalage fourni par le chargeur.
    let start_virt = physical_memory_offset + start_phys;

    // unsafe : la zone est marquée libre par le chargeur, et le décalage
    // physique la rend accessible. `init` est appelé une seule fois, avant
    // toute allocation, et la zone ne se chevauche pas.
    unsafe {
        ALLOCATOR.lock().init(start_virt as *mut u8, size);
    }
    Ok((start_virt, size))
}

/// Test simple : range 1000 entiers dans un Vec (donc dans le tas),
/// puis affiche leur somme. Un Vec grandit en réallouant : cela teste
/// aussi la libération de l'ancien bloc.
pub fn test_heap(serial: &mut impl Write) {
    let mut values: Vec<u32> = Vec::new();
    for i in 0..1000 {
        values.push(i);
    }
    let sum: u32 = values.iter().sum();
    let _ = writeln!(
        serial,
        "Tas : test Vec de {} entiers, somme = {} (attendu 499500)",
        values.len(),
        sum
    );
}
