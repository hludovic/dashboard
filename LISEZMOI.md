# Tableau de bord — version Rust pour Windows

Application de bureau native (Rust + egui), reprise du tableau de bord HTML :
journée de travail, outils (convertisseur pieds/pouces ↔ cm, générateur de mot de passe avec historique),
favoris, to-do, horloges Paris / Guadeloupe, calendrier (fériés, paie le 29), météo, thèmes Normal / Dracula / Nord.

## Compiler sous Windows

1. Installe **Visual Studio Build Tools** avec la charge de travail « Développement Desktop en C++ »
   (le linker MSVC est nécessaire à Rust sous Windows).
2. Installe **Rust** avec `rustup-init.exe` depuis https://rustup.rs (choix par défaut).
3. Dans un terminal, dans ce dossier :

   ```
   cargo build --release
   ```

   La première compilation télécharge les dépendances depuis crates.io et prend quelques minutes.
4. L'application est `target\release\tableau-de-bord.exe`. Tu peux la copier où tu veux et l'épingler à la barre des tâches.

Pour tester sans attendre l'optimisation : `cargo run` (une console s'ouvre à côté, c'est normal en mode debug).

## Où sont les données

`%APPDATA%\TableauDeBord\donnees.json` : thème, favoris, tâches, historique des mots de passe.
L'historique des mots de passe y est en clair : efface-le une fois tes mots de passe rangés.

## Reprendre les favoris de la version HTML

Dans la version HTML : Favoris › Gérer › Exporter. Puis ici : Favoris › Gérer › Importer, et choisis le fichier.

## Bon à savoir

- **Météo** : elle vient d'Open-Meteo (api.open-meteo.com). Derrière un proxy d'entreprise, elle peut ne pas se charger ;
  la case affiche alors « Météo indisponible » et le reste fonctionne.
- **Thème Auto** : suit le mode clair ou sombre de Windows (relu toutes les 5 secondes).
- **Favoris** : en mode normal, un clic ouvre le site dans le navigateur par défaut. En mode « Gérer », les flèches
  déplacent un favori ou une catégorie (pas de glisser-déposer dans cette version).

## Organisation du code

| Fichier | Contenu |
|---|---|
| `src/main.rs` | Lancement de la fenêtre |
| `src/app.rs` | Mise en page, thème, paramètres, enregistrement |
| `src/workday.rs` | Barre « Journée de travail » (horaires en haut du fichier) |
| `src/tools.rs` | Case Outils, convertisseur, générateur de mot de passe |
| `src/favorites.rs` | Favoris, fenêtre de modification, export / import |
| `src/todo.rs` | To-do |
| `src/calendar.rs` | Calendrier, jours fériés, jour de paie |
| `src/clocks.rs` | Horloges Paris / Guadeloupe |
| `src/weather.rs` | Météo |
| `src/theme.rs` | Couleurs des thèmes, lecture du thème Windows |
| `src/data.rs` | Données enregistrées |
