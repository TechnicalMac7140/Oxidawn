//! Timer matériel : le PIT envoie une interruption 100 fois par seconde.
//!
//! Une interruption arrête le code en cours, exécute un gestionnaire, puis
//! reprend le code là où il était. Avec le timer, le processeur peut dormir
//! (`hlt`) entre deux événements au lieu de tourner en boucle.

use alloc::boxed::Box;
use core::arch::asm;
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};
use x86_64::instructions::port::Port;

const TICKS_PER_SECOND: u64 = 100; // 100 interruptions par seconde (10 ms)
const FRIQUENCE_PIT: u64 = 1_193_182; // fréquence du PIT en Hz

// Compteur de ticks écrite par le gestionnaire, lue par le shell.
static TICKS: AtomicU64 = AtomicU64::new(0);

// Ports du PIC (contrôleur des interruptions) et du PIT (timer).
const PIC1_CMD: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_CMD: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;
const PIT_CHANNEL0: u16 = 0x40;
const PIT_COMMAND: u16 = 0x43;

// Une entrée de l'IDT (table des interruptions) : 16 octets.
#[repr(C)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,  // début de l'adresse du gestionnaire (bits 0..16)
    selector: u16,    // segment de code du noyau
    ist: u8,          // pile spéciale (0 = normale)
    type_attr: u8,    // 0x8E = porte d'interruption, anneau 0
    offset_mid: u16,  // milieu de l'adresse (bits 16..32)
    offset_high: u32, // fin de l'adresse (bits 32..64)
    reserved: u32,
}

impl IdtEntry {
    /// Entrée vide : le processeur ignore ce numéro d'interruption.
    const fn empty() -> Self {
        IdtEntry {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            reserved: 0,
        }
    }

    /// Entrée qui appelle `handler` dès que cette interruption arrive.
    fn new(handler: u64, selector: u16) -> Self {
        IdtEntry {
            offset_low: handler as u16,
            selector,
            ist: 0,
            type_attr: 0x8E, // présent, anneau 0, porte d'interruption
            offset_mid: (handler >> 16) as u16,
            offset_high: (handler >> 32) as u32,
            reserved: 0,
        }
    }
}

// Le format attendu par l'instruction `lidt` : taille de l'IDT - 1, puis adresse.
#[repr(C, packed)]
struct IdtPointer {
    limit: u16,
    base: u64,
}

/// Prépare le PIC, le PIT et l'IDT, puis active les interruptions.
pub fn init(serial: &mut impl Write) {
    // 1. On réserve les 256 entrées de l'IDT dans le tas (4 Kio) et on
    //    les laisse en mémoire pour toujours : le processeur s'en sert à
    //    chaque interruption, même après la fin de cette fonction.
    let idt: &'static mut [IdtEntry; 256] = Box::leak(Box::new([IdtEntry::empty(); 256]));

    // 2. Le sélecteur de code (CS) est le segment où tourne le noyau.
    let cs: u16;
    // unsafe : lire un registre du processeur ne modifie rien en mémoire.
    unsafe { asm!("mov {0:x}, cs", out(reg) cs, options(nomem, nostack, preserves_flags)) };

    // 3. Interruption 32 (IRQ0) = le timer, 33 (IRQ1) = le clavier.
    //    Les autres entrées restent vides.
    type Handler = extern "x86-interrupt" fn(x86_64::structures::idt::InterruptStackFrame);
    let timer_handler: Handler = timer_interrupt;
    idt[32] = IdtEntry::new(timer_handler as usize as u64, cs);
    let keyboard_handler: Handler = crate::keyboard::keyboard_interrupt;
    idt[33] = IdtEntry::new(keyboard_handler as usize as u64, cs);

    // 4. On charge l'IDT dans le processeur.
    let pointer = IdtPointer {
        limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
        base: idt.as_ptr() as u64,
    };
    // unsafe : `lidt` lit le pointeur en mémoire et le donne au processeur.
    // L'IDT reste valide pour toujours (allouée avec `Box::leak`).
    unsafe {
        asm!("lidt [{}]", in(reg) &pointer, options(readonly, nostack, preserves_flags));
    }

    // 5. On règle le matériel : d'abord le PIC, puis le PIT, puis `sti`.
    // unsafe : on écrit dans les ports d'E/S du PIC et du PIT, et on active
    // les interruptions une fois l'IDT en place.
    unsafe {
        remap_pic();
        start_pit();

        // Les deux gestionnaires ci-dessus sont écrits en Rust ; `sti`
        // autorise enfin le processeur à recevoir les interruptions.
        asm!("sti", options(nomem, nostack));
    }

    let _ = writeln!(
        serial,
        "Timer : PIT à {} Hz, interruptions activées",
        TICKS_PER_SECOND
    );
}

/// Nombre de ticks (une interruption du timer) depuis le démarrage.
pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

/// Nombre de secondes depuis le démarrage.
pub fn seconds() -> u64 {
    ticks() / TICKS_PER_SECOND
}

/// Gestionnaire de l'interruption 32 : appelé par le processeur à chaque tick.
extern "x86-interrupt" fn timer_interrupt(_frame: x86_64::structures::idt::InterruptStackFrame) {
    TICKS.fetch_add(1, Ordering::Relaxed);

    // EOI (« fin d'interruption ») : sans ça, le PIC n'envoie plus rien.
    let mut pic1_cmd: Port<u8> = Port::new(PIC1_CMD);
    // unsafe : on écrit un octet dans le port de commande du PIC.
    unsafe { pic1_cmd.write(0x20) };
}

/// Programme le PIC : le timer devient l'IRQ0 (numéro 32) et le clavier
/// l'IRQ1 (numéro 33). Toutes les autres sources sont masquées.
///
/// # Safety
/// Écrit dans les ports d'E/S du PIC ; à appeler une seule fois, avec les
/// interruptions désactivées.
unsafe fn remap_pic() {
    let mut pic1_cmd: Port<u8> = Port::new(PIC1_CMD);
    let mut pic1_data: Port<u8> = Port::new(PIC1_DATA);
    let mut pic2_cmd: Port<u8> = Port::new(PIC2_CMD);
    let mut pic2_data: Port<u8> = Port::new(PIC2_DATA);

    // Relit les données en attente (séquence classique d'initialisation).
    let mut wait: Port<u8> = Port::new(0x80);

    // unsafe : toutes ces écritures pilotent le contrôleur PIC.
    unsafe {
        wait.write(0); // petit délai

        pic1_cmd.write(0x11); // début d'initialisation (ICW1)
        pic2_cmd.write(0x11);
        wait.write(0);

        pic1_data.write(0x20); // IRQ0..7 → interruptions 32..39 (ICW2)
        pic2_data.write(0x28); // IRQ8..15 → interruptions 40..47
        wait.write(0);

        pic1_data.write(0x04); // le PIC2 est relié à la ligne 2 du PIC1 (ICW3)
        pic2_data.write(0x02);
        wait.write(0);

        pic1_data.write(0x01); // mode 8086 (ICW4)
        pic2_data.write(0x01);
        wait.write(0);

        // Masques : 0 = autorisée, 1 = masquée.
        pic1_data.write(0xFC); // IRQ0 (timer) et IRQ1 (clavier) autorisées
        pic2_data.write(0xFF); // toutes les IRQ du PIC2 sont masquées
    }
}

/// Règle le PIT (canal 0) pour qu'il envoie une interruption à 100 Hz.
///
/// # Safety
/// Écrit dans les ports d'E/S du PIT ; à appeler avec un PIC déjà réglé.
unsafe fn start_pit() {
    let mut command: Port<u8> = Port::new(PIT_COMMAND);
    let mut channel0: Port<u8> = Port::new(PIT_CHANNEL0);

    // Compteur = fréquence du PIT / interruptions voulues par seconde.
    let divisor = (FRIQUENCE_PIT / TICKS_PER_SECOND) as u16;

    // unsafe : on règle le canal 0 du PIT.
    unsafe {
        // 0x36 : canal 0, octets bas puis haut, mode 3 (onde carrée).
        command.write(0x36);
        channel0.write((divisor & 0xFF) as u8);
        channel0.write((divisor >> 8) as u8);
    }
}
