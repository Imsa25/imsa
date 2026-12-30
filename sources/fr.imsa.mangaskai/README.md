# Mangas Kaï · français

Catalogue par mise à jour, recherche par mots, fiches, chapitres et pages illustrées. Les webnovels sont exclus.

Adaptation Rust pour [Aidoku](https://github.com/Aidoku/aidoku-rs) à partir du fonctionnement de [l’extension Keiyoushi](https://github.com/keiyoushi/extensions-source/tree/main/src/fr/mangasoriginesfr). Les données et l’icône proviennent de [Mangas Kaï](https://mangaskai.com).

Depuis ce répertoire avec Rust stable et Python 3, exécuter

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
python package.py
```

Le paquet est écrit dans le dossier parent. Pour une nouvelle version, modifier res/source.json avant compilation puis synchroniser index.min.json à la racine.

## Version 2

L’accueil présente les dernières sorties, les titres populaires de la semaine et les mieux notés. La recherche combine les genres inclus ou exclus, le type, le statut, le nombre de chapitres et la note minimale. Le tri alphabétique ignore les accents courants.
