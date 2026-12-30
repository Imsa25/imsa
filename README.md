# IMSA

Liste personnelle de sources pour [Aidoku](https://github.com/Aidoku/Aidoku).

## Ajouter la liste

Dans les réglages d’Aidoku, ouvrir les listes de sources, toucher **+** et coller cette adresse.

```text
https://raw.githubusercontent.com/Imsa25/imsa/main/index.min.json
```

## Sources disponibles

Mangas Kaï v2 et Manga-Scantrad v1 sont disponibles dans la liste principale. Les premières versions d’AnimeSama, AstralManga, Lelmanga et Yurei Scan ajoutent la recherche, les fiches, les chapitres et la lecture. Lelmanga propose aussi des filtres. AnimeSama utilise la numérotation du serveur et le titre principal de l’œuvre. Les éditions alternatives et les chapitres spéciaux peuvent manquer ou porter un autre numéro.

Les quatre nouveaux modules WebAssembly ont été testés sur des réponses enregistrées des sites. Les premiers et derniers fichiers image ont été vérifiés séparément. Les six sources de la liste principale ont été confirmées sur iPhone. AstralManga nécessite les cookies du site pour charger les images.

## Liste de test facultative

- Mangakawaii v2 conserve les chapitres déjà chargés si la page suivante est inaccessible. La liste peut alors être incomplète.
- CrunchyScan v2 utilise le tri par popularité du site et signale les erreurs HTTP du catalogue. Le site était inaccessible depuis l’environnement de test (HTTP 503).

```text
https://raw.githubusercontent.com/Imsa25/imsa/main/tests.min.json
```

Epsilon Scan, Japscan et Scan-Manga restent en attente. BigSolo, Blue Solo, FMTeam et Sushi-Scan sont déjà disponibles dans [Aidoku Community](https://github.com/Aidoku-Community/sources).

## Compilation des nouvelles sources

Depuis la racine du dépôt avec Rust stable et Python 3, par exemple pour Yurei Scan

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path sources/fr.imsa.yureiscan/Cargo.toml
python3 package.py yureiscan
```

Les extensions partagent le code de [reader.rs](shared/reader.rs), sauf Lelmanga et Manga-Scantrad qui utilisent les bibliothèques MangaThemesia et Madara. Les adaptations Rust et les icônes des sept nouvelles sources se fondent sur [Keiyoushi](https://github.com/keiyoushi/extensions-source/tree/1dea1ccd57d97af9ff37b1ab66b62ad1d599df87/src/fr) ([Apache 2.0](LICENSE-APACHE)). Les deux intégrations de bibliothèques adaptent les exemples [Aidoku Community](https://github.com/Aidoku-Community/sources/tree/702aa4dd032e2a4a5b61a6c4b0f79afc98b19090/sources) sous [licence MIT](LICENSE-MIT).

## Maintenir la liste

Le fichier [index.min.json](index.min.json) contient le nom de la liste et le tableau `sources`. Pour chaque nouvelle source, publier le paquet Aidoku (.aix) et son icône avant d’ajouter les métadonnées à l’index. Utiliser un identifiant unique et augmenter la version à chaque mise à jour.

La page [index.html](index.html) peut être publiée avec GitHub Pages depuis la racine de la branche `main`.

Format inspiré du [catalogue communautaire](https://github.com/Aidoku-Community/sources). IMSA est une liste indépendante.
