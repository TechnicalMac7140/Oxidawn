# Contributing

Thank you for helping! This project is a learning tool: clarity comes
before speed.

## Setup

1. Install rustup and QEMU (see the README).
2. Clone the repository.
3. Run `cargo run`: QEMU must show `Bonjour` and the terminal must show the
   `Bonjour` line from the serial port.

## Rules

- Write clearly and simply before adding code.
- One small step at a time.
- Keep code short and commented.
- No `unsafe` block without a comment that explains why it is safe and what
  it does.
- Send messages to the serial port too, so the result can be checked in the
  terminal.
- Never say it works without running it in QEMU.
- Never write to a real disk or a USB stick: tests run only in QEMU.
- Make a Git commit after each successful step.

## Propose a change

1. Create a branch: `git switch -c my-change`.
2. Make your change and check it with `cargo run`.
3. Write a short commit message that says why.
4. Open a pull request and tell us how you tested it in QEMU.
