<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <b>Русский</b> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>Это перевод; основная версия — английский <a href="README.md">README</a>.</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Живые обои для Windows, которые почти не расходуют ресурсы.</b><br>
  Написано на Rust.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Скачать для Windows</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">Все версии</a>
</p>

<img alt="Библиотека Marea с шестью живыми обоями" src="docs/library.png" width="100%">

## Возможности

- **Лёгкость.** Работу выполняет видеодекодер видеокарты. Открытым остаётся только небольшой движок в трее.
- **Отдыхает, когда его не видно.** Останавливается за окнами, в полноэкранных играх и при заблокированном экране.
- **Обои прямо в приложении.** Ищите и скачивайте с MotionBGs или добавляйте свои видео.
- **Wallpaper Engine.** Переносит ваши видеообои и записывает сцены в виде цикла, без звука и интерактивности. Для записи нужен установленный Wallpaper Engine.
- **FPS на ваш выбор.** Ограничьте до 15, 24, 30 или 60 либо оставьте исходный.

## Установка

1. Распакуйте архив в постоянную папку. Обе программы должны лежать рядом.
2. Откройте `marea.exe` и выберите обои.
3. Чтобы обои включались вместе с Windows, включите «Empezar con Windows» в разделе «Ajustes».

> [!NOTE]
> Программа не подписана, поэтому Windows может показать предупреждение: **Подробнее › Выполнить в любом случае**.

Некоторые видео записаны в форматах, которые Windows не воспроизводит сама (HEVC, VP9). Если установлен [ffmpeg](https://ffmpeg.org), Marea их преобразует.

Проверено в Windows 11. Пока приложение доступно только на испанском.

## Сборка

```
cargo build --release
```

Подробнее (на английском): [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Лицензия

[MIT](LICENSE)
