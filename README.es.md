<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Español</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>Esta es una traducción; la referencia es el <a href="README.md">README</a> en inglés.</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Fondos animados para Windows que apenas consumen.</b><br>
  Escrito en Rust.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Descargar para Windows</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">Todas las versiones</a>
</p>

<img alt="La biblioteca de Marea, con seis fondos animados" src="docs/library.png" width="100%">

## Qué hace

- **Ligero.** El trabajo lo hace el decodificador de vídeo de la gráfica. Solo queda abierto un pequeño motor en la bandeja.
- **Descansa cuando no se ve.** Se para detrás de las ventanas, con juegos a pantalla completa y con la sesión bloqueada.
- **Fondos dentro de la app.** Busca y descarga de MotionBGs, o añade tus propios vídeos.
- **Wallpaper Engine.** Trae tus fondos de vídeo y graba las escenas en bucle, sin sonido ni interacción. Para grabar hace falta tener Wallpaper Engine instalado.
- **Los FPS que quieras.** Limítalos a 15, 24, 30 o 60, o deja los originales.

## Instalar

1. Descomprime la descarga en una carpeta fija. Los dos programas tienen que estar juntos.
2. Abre `marea.exe` y elige un fondo.
3. Para tenerlo siempre al encender, activa «Empezar con Windows» en «Ajustes».

> [!NOTE]
> El programa no está firmado y Windows puede avisar: **Más información › Ejecutar de todas formas**.

Algunos vídeos usan formatos que Windows no reproduce de serie (HEVC, VP9). Con [ffmpeg](https://ffmpeg.org) instalado, Marea los convierte.

Probado en Windows 11. La aplicación está solo en español por ahora.

## Compilar

```
cargo build --release
```

Más detalles (en inglés) en [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Licencia

[MIT](LICENSE)
