# mon-noyau

A small x86_64 operating system written in Rust, made for learning how a
computer works, from the first printed character to a tiny shell.

[Version française](README.fr.md)

## What works

- The kernel boots in QEMU (BIOS mode) and shows `Bonjour` on the screen
  and on the serial port (COM1).
- It prints the memory map on the serial port.
- It sets 1 MiB of RAM aside as a heap and runs a small `Vec` test
  (the sum of 1 to 1000 equals 499500).
- The PIT timer sends 100 interruptions per second. Between events the CPU
  sleeps (`hlt`) instead of spinning in a loop.
- The PS/2 keyboard works by interrupts (IRQ1, interrupt 33): each key
  wakes the CPU and its code waits in a small queue. It uses a French
  AZERTY layout (letters, accents, Shift, space, Enter and Backspace).
  Each typed character is shown on the screen and on the serial port.
- It starts a small shell with five commands:

  | Command | Action |
  | --- | --- |
  | `aide` | lists the commands |
  | `efface` | clears the screen |
  | `memoire` | prints usable RAM and the number of free zones |
  | `echo <text>` | prints the text again |
  | `temps` | prints seconds and timer ticks since boot |

## Requirements

- [rustup](https://rustup.rs)
- [QEMU](https://www.qemu.org) (`qemu-system-x86_64`)

On macOS: `brew install rustup qemu`. On Linux, use your package manager
(for example `apt install qemu-system-x86`).

The toolchain is pinned in `rust-toolchain.toml`: it uses the Rust
`nightly` channel with the `llvm-tools`, `rustfmt` and `rust-src`
components and the `x86_64-unknown-none` target. `rustup` installs them on
the first run.

## Run

One command, from the repository root:

```sh
cargo run
```

QEMU opens a window and shows `Bonjour`. The same line appears in the
terminal through the serial port. Type on the keyboard in the QEMU window:
each key is shown on the screen and in the terminal. Close QEMU (or press
`Ctrl+C`) to stop.

Without a window (everything in the terminal):

```sh
cargo run -- --headless
```

## Project layout

| Path | Role |
| --- | --- |
| `kernel/src/main.rs` | Kernel entry point, boot sequence and main loop |
| `kernel/src/screen.rs` | Drawing on the graphical screen (framebuffer) |
| `kernel/src/serial.rs` | Serial port COM1 (0x3F8) |
| `kernel/src/keyboard.rs` | PS/2 keyboard: interrupt handler, queue and AZERTY layout |
| `kernel/src/timer.rs` | PIT timer (100 Hz), PIC and IDT (interruptions 32 and 33) |
| `kernel/src/memory.rs` | Memory map and heap (allocator) |
| `kernel/src/shell.rs` | Shell: command line and commands |
| `build.rs` | Builds the BIOS boot disk image |
| `src/main.rs` | Starts QEMU with that image |

## Roadmap

- [x] Kernel that boots and shows `Bonjour`
- [x] Keyboard
- [x] Memory management
- [x] Small shell
- [x] Timer and interrupts

## Limits

- Boots in BIOS mode only (no UEFI), tested in QEMU only, not on real
  hardware.
- Single CPU. The timer only counts ticks: no multitasking and no
  preemption. The keyboard interrupts (IRQ1) wake the CPU too; a key code
  waits in a queue of 64 entries.
- No filesystem, no process, no network.
- Command names and messages are in French.
- Keyboard: French AZERTY layout only (PC positions), no Caps Lock, no
  dead keys (^ and ¨ give the plain character), no arrow keys and no
  command history.
- The shell line has no fixed limit (it grows in the heap), but the screen
  only scrolls by clearing itself when it is full.
- `memoire` shows the free RAM seen at boot; it does not track allocations
  made after boot.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
