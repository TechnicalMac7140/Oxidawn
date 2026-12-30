//! Port série COM1 (0x3F8) : écrit les messages dans le terminal de QEMU.

use core::fmt::{self, Write};
use x86_64::instructions::port::Port;

const COM1: u16 = 0x3F8;

pub struct Serial {
    data: Port<u8>,   // octets à envoyer
    status: Port<u8>, // état de l'émetteur
}

impl Serial {
    pub fn new() -> Self {
        let mut data: Port<u8> = Port::new(COM1);
        let mut interrupt: Port<u8> = Port::new(COM1 + 1);
        let mut fifo: Port<u8> = Port::new(COM1 + 2);
        let mut line: Port<u8> = Port::new(COM1 + 3);
        let mut modem: Port<u8> = Port::new(COM1 + 4);

        // unsafe : on écrit dans les ports d'E/S du port série.
        // C'est le seul moyen de parler au matériel, et ces ports
        // appartiennent uniquement au port série.
        unsafe {
            interrupt.write(0x00); // pas d'interruptions
            line.write(0x80); // DLAB = 1 pour régler le débit
            data.write(0x01); // diviseur 1 : 115200 bauds
            interrupt.write(0x00);
            line.write(0x03); // 8 bits, pas de parité, 1 bit d'arrêt
            fifo.write(0xC7); // FIFO activé et vidé
            modem.write(0x0B); // prêt à émettre
        }

        Serial {
            data,
            status: Port::new(COM1 + 5),
        }
    }

    fn write_byte(&mut self, byte: u8) {
        // unsafe : `read` et `write` touchent des ports d'E/S.
        // On attend que l'émetteur soit vide (bit 5), puis on envoie l'octet.
        unsafe {
            while self.status.read() & 0x20 == 0 {}
            self.data.write(byte);
        }
    }
}

impl Write for Serial {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.write_byte(b'\r'); // retour en début de ligne
            }
            self.write_byte(byte);
        }
        Ok(())
    }
}
