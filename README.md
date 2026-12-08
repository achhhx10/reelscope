# ReelScope

Veille Instagram locale : import de publications, transcription Whisper, comptes
rendus et catalogue d'outils. Application de bureau en Rust (egui), sans compte,
sans serveur, toutes les données restent sur la machine.

## Ce que fait l'application

- **Import** — depuis une capture Brave (cookies locaux), une boîte de dépôt de
  fichiers, ou un lien collé à la main.
- **Transcription** — Whisper en local (`vendor/whisper/`), aucune clé d'API.
  Détection de langue, marquage des publications sans parole (photo, carrousel,
  musique seule) pour ne pas les retenter indéfiniment.
- **Compte rendu** — un digest markdown par jour, groupé par thématique, écrit
  dans `~/Library/Application Support/ReelScope/rapports/`.
- **Catalogue d'outils** — les outils dont parlent les réels, rangés par famille,
  avec le nombre de citations, les étoiles GitHub annoncées et les liens cités.

## Le catalogue d'outils, et sa limite assumée

Le catalogue repose sur une **liste fermée** (`TOOLS` dans `src/tools.rs`). Un
outil absent de cette liste n'est pas repéré. C'est un choix, pas un oubli : la
détection libre des majuscules sur du texte transcrit produit du bruit — Whisper
met une majuscule en début de phrase, et « Alors », « Juste », « Voilà » arrivent
en tête. Sur le corpus mesuré, cela donnait plus de 400 « noms » dont une
minorité seulement était un outil.

Une seconde constante, `VERIFIES`, porte un autre rôle : elle note les outils
dont le nom a été **lu à l'image** lors d'une vérification visuelle des planches
de frames, avec un niveau de confiance et un lien attesté. Whisper déforme les
noms propres — « Maul » et « Mall » pour **Mole**, sur trois réels différents —
et seule l'image tranche. Le rapport affiche donc :

```
- **Mole** — 3 reel(s)
  - ✔ vérifié à l'image (haute) · `github.com/tw93/mole`
```

Un outil connu du catalogue mais jamais vérifié visuellement n'a pas cette
ligne : l'absence du verdict est une information, pas un défaut d'affichage.

## Compiler

```bash
cd app
cargo build --release      # binaire : target/release/reelscope
cargo test --release       # 32 tests
```

Dépendances : Rust stable. `egui`/`eframe` sont les seules dépendances
graphiques. Rien à installer pour la transcription : le binaire Whisper et le
modèle sont dans `vendor/whisper/` (non versionnés, voir plus bas).

## Lancer

```bash
./target/release/reelscope                 # interface
./target/release/reelscope --report        # digest du jour, sans fenêtre
./target/release/reelscope --tools-report  # catalogue d'outils, sans fenêtre
./target/release/reelscope --refresh       # import + transcription + rapports
./target/release/reelscope --import FICHIER
./target/release/reelscope --transcribe-pending --limit 20
./target/release/reelscope --schedule-daily 8 30   # tâche quotidienne
```

## Données

Tout vit dans `~/Library/Application Support/ReelScope/` :

- `reelscope.tsv` — la base, TSV versionné en tête (`REELSCOPE1`). Une ligne par
  réel, 15 colonnes, échappement `\t` / `\n`.
- `rapports/` — les digests et les catalogues produits.
- `boite-de-depot/` — les fichiers déposés à importer.

Aucune donnée ne quitte la machine.

## Limites connues

- **La lecture visuelle n'est pas intégrée à l'application.** Vérifier un nom à
  l'image (les planches 2×2) se fait hors de l'app ; `VERIFIES` est la trace de ce
  travail, saisie à la main.
- **Le catalogue ne voit que ce qu'il connaît.** Environ la moitié des réels
  vérifiés ne nomment aucun outil à l'écran : ce sont des listes de techniques,
  des conseils, des démonstrations sans produit. Ce n'est pas une erreur de
  détection, c'est la nature du corpus.
- **Import limité à Instagram.** Pas d'autre source, pas de compte.
