# mon-noyau

Un petit système d'exploitation en Rust pour x86_64, écrit pour comprendre
comment fonctionne un ordinateur, du premier caractère affiché jusqu'au
shell.

[English version](README.md)

## Ce qui marche

- Le noyau démarre dans QEMU (mode BIOS) et affiche `Bonjour` à l'écran et
  sur le port série (COM1).
- Il affiche la carte mémoire sur le port série.
- Il réserve 1 Mio de RAM pour un petit tas et lance un test `Vec` (la somme
  de 1 à 1000 vaut 499500).
- Le timer PIT envoie 100 interruptions par seconde. Entre deux événements,
  le processeur dort (`hlt`) au lieu de tourner en boucle.
- Le clavier PS/2 fonctionne par interruptions (IRQ1, interruption 33) :
  chaque touche réveille le processeur et son code attend dans une petite
  file. Disposition AZERTY française (lettres, accents, Maj, espace, Entrée
  et Retour arrière). Chaque caractère tapé s'affiche à l'écran et sur le
  port série.
- Il lance un petit shell avec cinq commandes :

  | Commande | Action |
  | --- | --- |
  | `aide` | liste les commandes |
  | `efface` | efface l'écran |
  | `memoire` | affiche la RAM utilisable et le nombre de zones libres |
  | `echo <texte>` | réaffiche le texte donné |
  | `temps` | affiche les secondes et les ticks du timer depuis le démarrage |

## Prérequis

- [rustup](https://rustup.rs)
- [QEMU](https://www.qemu.org) (`qemu-system-x86_64`)

Sur macOS : `brew install rustup qemu`. Sur Linux, utilise le gestionnaire de
paquets (par exemple `apt install qemu-system-x86`).

La chaîne d'outils est fixée dans `rust-toolchain.toml` : canal `nightly` de
Rust, composants `llvm-tools`, `rustfmt` et `rust-src`, et cible
`x86_64-unknown-none`. `rustup` les installe au premier lancement.

## Lancer

Une seule commande, depuis la racine du dépôt :

```sh
cargo run
```

QEMU ouvre une fenêtre et affiche `Bonjour`. La même ligne arrive dans le
terminal par le port série. Tape au clavier dans la fenêtre QEMU : chaque
touche s'affiche à l'écran et dans le terminal. Ferme QEMU (ou `Ctrl+C`)
pour arrêter.

Sans fenêtre (tout dans le terminal) :

```sh
cargo run -- --headless
```

## Structure

| Chemin | Rôle |
| --- | --- |
| `kernel/src/main.rs` | Point d'entrée du noyau, démarrage et boucle principale |
| `kernel/src/screen.rs` | Écriture sur l'écran graphique (framebuffer) |
| `kernel/src/serial.rs` | Port série COM1 (0x3F8) |
| `kernel/src/keyboard.rs` | Clavier PS/2 : gestionnaire d'interruption, file et AZERTY |
| `kernel/src/timer.rs` | Timer PIT (100 Hz), PIC et IDT (interruptions 32 et 33) |
| `kernel/src/memory.rs` | Carte mémoire et tas (allocateur) |
| `kernel/src/shell.rs` | Shell : ligne de commande et commandes |
| `build.rs` | Crée l'image disque amorçable BIOS |
| `src/main.rs` | Lance QEMU avec cette image |

## Feuille de route

- [x] Noyau qui démarre et affiche `Bonjour`
- [x] Clavier
- [x] Gestion de la mémoire
- [x] Petit shell
- [x] Timer et interruptions

## Limites

- Démarre en mode BIOS seulement (pas d'UEFI), testé uniquement dans QEMU,
  pas sur un vrai ordinateur.
- Un seul processeur. Le timer compte seulement les ticks : pas de
  multitâche ni de préemption. Le clavier interrompt aussi (IRQ1) pour
  réveiller le processeur ; un code touche attend dans une file de 64 cases.
- Pas de système de fichiers, pas de processus, pas de réseau.
- Les noms de commandes et les messages sont en français.
- Clavier : disposition AZERTY française seulement (positions PC), pas de
  Verrouillage majuscules, pas de touches mortes (`^` et `¨` donnent le
  caractère simple), pas de flèches, pas d'historique des commandes.
- La ligne du shell n'a pas de limite fixe (elle grandit dans le tas), mais
  l'écran défile seulement en s'effaçant quand il est plein.
- `memoire` montre la RAM libre vue au démarrage ; elle ne suit pas les
  allocations faites après le démarrage.

## Contribuer

Voir [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE)
