# IMSA

Liste personnelle de sources pour [Aidoku](https://github.com/Aidoku/Aidoku).

## Un seul lien pour IMSA

Si IMSA figure déjà dans les listes de sources, garde une seule entrée IMSA et retire les entrées IMSA Tests. Pour les mises à jour, tire vers le bas dans **Parcourir**.

Dans les réglages d’Aidoku, ouvrir les listes de sources, toucher **+** et coller cette adresse.

```text
https://raw.githubusercontent.com/Imsa25/imsa/main/index.min.json
```

## Sources disponibles

La liste regroupe 21 sources. Les nouvelles rubriques restent à confirmer sur iPhone.

AnimeSama, Aniverse, AstralManga, Banchan Scan, Blossom Scans, ChaosTrad, Dassou Scan, FuryoSquad, Lelmanga, Lelscan-VF, Lelscan.net, Manga-Scantrad, Mangakawaii, MangaNova, Mangas Kaï, Nebula Scans, Pantheon Scan, Poseidon Scans, Scan VF, ScanR, Yurei Scan.

MangaNova affiche les chapitres liés depuis la fiche publique. AnimeSama peut omettre des éditions alternatives. AstralManga nécessite les cookies du site pour charger les images.

Mangakawaii conserve les chapitres déjà chargés si la page suivante est inaccessible. La liste peut alors être incomplète.

BigSolo, Blue Solo, FMTeam et Sushi-Scan sont déjà disponibles dans [Aidoku Community](https://github.com/Aidoku-Community/sources).

## Accueil et filtres

Dans **Parcourir**, actualise la liste et installe les mises à jour des sources déjà présentes. Tu peux ensuite ouvrir chaque source pour accéder aux rubriques et à la recherche filtrée. Les identifiants des séries restent inchangés.

| Sources | Rubriques et filtres disponibles |
| --- | --- |
| Mangas Kaï | Sorties, popularité hebdomadaire, notes, genres, type, statut et minimum de chapitres |
| Aniverse, AstralManga, Dassou Scan | Classements et filtres par type ou statut |
| Mangakawaii | Sorties, lectures, notes, type, statut et minimum de chapitres dans le catalogue sans recherche par titre |
| Blossom Scans | Sorties, popularité, nouveautés, genres et statut |
| Banchan Scan | Mises à jour, lectures du jour et ordre alphabétique |
| AnimeSama, Lelscan-VF, Scan VF | Sorties et catalogue par genre |
| Yurei Scan | Sorties, statut et ordre alphabétique |
| Nebula Scans | Mises à jour, notes, ordre alphabétique, type et minimum de chapitres. Le lecteur utilise la vue web intégrée d’Aidoku 0.8.4 ou plus récent. |
| Lelscan.net | Dernières sorties, recherche par titre et ordre alphabétique. Cette source est indépendante de Lelscan-VF. |
| ScanR | Dernières sorties, ordre alphabétique et minimum de chapitres. Seuls les chapitres publics hébergés directement par la team sont proposés. Les séries peuvent donc être incomplètes et certaines couvertures externes indisponibles. |
| Poseidon Scans | Catalogue et dernières sorties |
| ChaosTrad | Date de sortie et ordre alphabétique |
| FuryoSquad, MangaNova | A à Z et Z à A |
| Lelmanga | Classement des lectures et nouvelles séries en complément des rubriques du site |
| Manga-Scantrad, Pantheon Scan | Sorties, lectures, notes et recherche par auteur ou dessinateur |

## Compilation des nouvelles sources

Depuis la racine du dépôt avec Rust stable et Python 3, par exemple pour Yurei Scan

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path sources/fr.imsa.yureiscan/Cargo.toml
python3 package.py yureiscan
```

Les extensions utilisent les [modules partagés](shared/) ou les bibliothèques MangaThemesia et Madara. Les adaptations Rust et les icônes se fondent sur [Keiyoushi](https://github.com/keiyoushi/extensions-source/tree/1dea1ccd57d97af9ff37b1ab66b62ad1d599df87/src/fr) ([Apache 2.0](LICENSE-APACHE)). Les intégrations de bibliothèques adaptent les exemples [Aidoku Community](https://github.com/Aidoku-Community/sources/tree/702aa4dd032e2a4a5b61a6c4b0f79afc98b19090/sources) sous [licence MIT](LICENSE-MIT).

## Maintenir la liste

Le fichier [index.min.json](index.min.json) contient le nom de la liste et le tableau `sources`. Pour chaque nouvelle source, publier le paquet Aidoku (.aix) et son icône avant d’ajouter les métadonnées à l’index. Utiliser un identifiant unique et augmenter la version à chaque mise à jour.

La page [index.html](index.html) peut être publiée avec GitHub Pages depuis la racine de la branche `main`.

Format inspiré du [catalogue communautaire](https://github.com/Aidoku-Community/sources). IMSA est une liste indépendante.
