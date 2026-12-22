<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>Deutsch</b> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>Dies ist eine Übersetzung; maßgeblich ist die englische <a href="README.md">README</a>.</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Animierte Hintergründe für Windows, die kaum Ressourcen brauchen.</b><br>
  In Rust geschrieben.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Für Windows herunterladen</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">Alle Versionen</a>
</p>

<img alt="Die Marea-Bibliothek mit sechs animierten Hintergründen" src="docs/library.png" width="100%">

## Was es kann

- **Sparsam.** Die Arbeit übernimmt der Videodecoder der Grafikkarte. Offen bleibt nur eine kleine Engine im Infobereich.
- **Pausiert, wenn man nichts sieht.** Hinter Fenstern, bei Vollbildspielen und bei gesperrtem Bildschirm hält es an.
- **Hintergründe direkt in der App.** Auf MotionBGs suchen und herunterladen oder eigene Videos hinzufügen.
- **Wallpaper Engine.** Übernimmt deine Video-Hintergründe und nimmt Szenen als Schleife auf, ohne Ton und Interaktion. Zum Aufnehmen muss Wallpaper Engine installiert sein.
- **FPS nach Wunsch.** Auf 15, 24, 30 oder 60 begrenzen oder das Original behalten.

## Installieren

1. Entpacke den Download in einen festen Ordner. Beide Programme müssen zusammenbleiben.
2. Öffne `marea.exe` und wähle einen Hintergrund.
3. Für jeden Start: „Empezar con Windows“ unter „Ajustes“ einschalten.

> [!NOTE]
> Das Programm ist nicht signiert, daher kann Windows warnen: **Weitere Informationen › Trotzdem ausführen**.

Manche Videos haben Formate, die Windows nicht von Haus aus abspielt (HEVC, VP9). Mit installiertem [ffmpeg](https://ffmpeg.org) wandelt Marea sie um.

Getestet unter Windows 11. Die App gibt es vorerst nur auf Spanisch.

## Selbst kompilieren

```
cargo build --release
```

Mehr dazu (auf Englisch) in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Lizenz

[MIT](LICENSE)
