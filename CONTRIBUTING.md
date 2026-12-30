# Contribuer

Merci de vouloir aider ! Ce projet est un outil d'apprentissage : la clarté
passe avant la vitesse.

## Mettre en place

1. Installe rustup et QEMU (voir le README).
2. Clone le dépôt.
3. Lance `cargo run` : QEMU doit afficher « Bonjour » et le terminal doit
   montrer la ligne `Bonjour` venue du port série.

## Règles

- Explique en français, simplement, avant d'ajouter du code.
- Une petite étape à la fois.
- Code court et commenté.
- Aucun bloc `unsafe` sans commentaire qui explique pourquoi il est sûr et
  ce qu'il fait.
- Envoie les messages sur le port série pour pouvoir vérifier le résultat
  dans le terminal.
- Ne dis jamais que ça marche sans l'avoir lancé dans QEMU.
- N'écris rien sur un vrai disque ni sur une clé USB : les tests se font
  uniquement dans QEMU.
- Fais un commit Git après chaque étape réussie.

## Proposer une modification

1. Crée une branche : `git switch -c ma-modification`.
2. Fais ta modification et vérifie-la avec `cargo run`.
3. Écris un message de commit court qui dit pourquoi.
4. Ouvre une pull request.
