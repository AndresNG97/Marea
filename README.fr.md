<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Français</b> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>Ceci est une traduction ; la référence est le <a href="README.md">README</a> en anglais.</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Des fonds d’écran animés pour Windows qui ne consomment presque rien.</b><br>
  Écrit en Rust.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Télécharger pour Windows</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">Toutes les versions</a>
</p>

<img alt="La bibliothèque de Marea avec six fonds animés" src="docs/library.png" width="100%">

## Ce qu’il fait

- **Léger.** Le décodeur vidéo de la carte graphique fait le travail. Seul un petit moteur reste ouvert dans la zone de notification.
- **Se repose quand on ne le voit pas.** Il s’arrête derrière les fenêtres, pendant les jeux en plein écran et quand la session est verrouillée.
- **Des fonds dans l’application.** Cherchez et téléchargez depuis MotionBGs, ou ajoutez vos propres vidéos.
- **Wallpaper Engine.** Récupère vos fonds vidéo et enregistre les scènes en boucle, sans son ni interaction. L’enregistrement nécessite Wallpaper Engine.
- **Les FPS de votre choix.** Limitez-les à 15, 24, 30 ou 60, ou gardez ceux d’origine.

## Installer

1. Décompressez le téléchargement dans un dossier permanent. Les deux programmes doivent rester ensemble.
2. Ouvrez `marea.exe` et choisissez un fond.
3. Pour l’avoir à chaque démarrage, activez « Empezar con Windows » dans « Ajustes ».

> [!NOTE]
> Le programme n’est pas signé et Windows peut afficher un avertissement : **Informations complémentaires › Exécuter quand même**.

Certaines vidéos utilisent des formats que Windows ne lit pas de lui-même (HEVC, VP9). Si [ffmpeg](https://ffmpeg.org) est installé, Marea les convertit.

Testé sous Windows 11. L’application n’existe qu’en espagnol pour l’instant.

## Compiler

```
cargo build --release
```

Plus de détails (en anglais) dans [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Licence

[MIT](LICENSE)
