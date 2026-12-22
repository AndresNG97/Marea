<p align="center">
  <b>English</b> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Animated wallpapers for Windows that barely use any resources.</b><br>
  Written in Rust.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Download for Windows</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">All versions</a>
</p>

<img alt="The Marea library, with six animated wallpapers" src="docs/library.png" width="100%">

## What it does

- **Light.** The graphics card’s video decoder does the work. Nothing else stays open but a small engine in the tray.
- **Rests when you can’t see it.** It stops behind windows, during full-screen games and when the screen is locked.
- **Wallpapers inside the app.** Search and download from MotionBGs, or add your own videos.
- **Wallpaper Engine.** Brings over your video wallpapers and records scenes as loops, without sound or interaction. Recording needs Wallpaper Engine installed.
- **Your choice of FPS.** Limit it to 15, 24, 30 or 60, or keep the original.

## Install

1. Unzip the download into a folder you will keep. Both programs must stay together.
2. Open `marea.exe` and pick a wallpaper.
3. To have it at every start, turn on “Empezar con Windows” in “Ajustes”.

> [!NOTE]
> The program is not signed, so Windows may show a warning: **More info › Run anyway**.

Some videos use formats Windows can’t play on its own (HEVC, VP9). With [ffmpeg](https://ffmpeg.org) installed, Marea converts them.

Tested on Windows 11. The app itself is only in Spanish for now.

## Build from source

```
cargo build --release
```

Details in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## License

[MIT](LICENSE)
