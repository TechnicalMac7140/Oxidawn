# mon-noyau

Un petit système d'exploitation en Rust pour x86_64, écrit pour comprendre
comment fonctionne un ordinateur, du premier octet affiché jusqu'au shell.

Le noyau démarre dans QEMU, affiche « Bonjour » à l'écran, l'envoie aussi
sur le port série. Il affiche la carte mémoire sur le port série, réserve
1 Mio de RAM pour un petit tas (allocation d'un `Vec` de test), puis lance
un petit shell.

## Prérequis (macOS)

- [rustup](https://rustup.rs) (`brew install rustup`)
- [QEMU](https://www.qemu.org) (`brew install qemu`)
- Le dépot épingle la chaîne `nightly` dans `rust-toolchain.toml` avec les
  composants `llvm-tools`, `rustfmt`, `rust-src` et la cible
  `x86_64-unknown-none`. `rustup` les installe au premier lancement.

## Lancer

Une seule commande, depuis la racine du dépot :

```sh
cargo run
```

QEMU ouvre une fenêtre et affiche « Bonjour ». La même ligne s'affiche dans
le terminal par le port série. Tape au clavier dans la fenêtre QEMU : chaque
touche s'affiche à l'écran et dans le terminal. Ferme QEMU (ou `Ctrl+C`)
pour arrêter.

Le shell propose quatre commandes :

- `aide` : liste les commandes ;
- `efface` : efface l'écran ;
- `memoire` : affiche la RAM utilisable et le nombre de zones libres ;
- `echo <texte>` : réaffiche le texte donné.

Sans fenêtre (tout dans le terminal) :

```sh
cargo run -- --headless
```

## Structure

| Chemin | Rôle |
| --- | --- |
| `kernel/src/main.rs` | Point d'entrée du noyau, démarrage et boucle clavier |
| `kernel/src/screen.rs` | Écriture sur l'écran graphique (framebuffer) |
| `kernel/src/serial.rs` | Port série COM1 (0x3F8) |
| `kernel/src/keyboard.rs` | Lecture du clavier PS/2 |
| `kernel/src/memory.rs` | Carte mémoire et tas (allocateur) |
| `kernel/src/shell.rs` | Shell : ligne de commande et commandes |
| `build.rs` | Crée l'image disque amorçable BIOS |
| `src/main.rs` | Lance QEMU avec cette image |

## Feuille de route

- [x] Noyau qui démarre et affiche « Bonjour »
- [x] Clavier
- [x] Gestion de la mémoire
- [x] Petit shell

## Contribuer

Voir [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE)
