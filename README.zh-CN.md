<p align="center">
  <a href="README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>本文为翻译，请以英文版 <a href="README.md">README</a> 为准。</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>几乎不占用资源的 Windows 动态壁纸。</b><br>
  使用 Rust 编写。
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ 下载 Windows 版</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">所有版本</a>
</p>

<img alt="Marea 的壁纸库，包含六张动态壁纸" src="docs/library.png" width="100%">

## 功能

- **轻量。** 由显卡的视频解码器完成工作，常驻的只有托盘中的一个小引擎。
- **看不见时就休息。** 被窗口遮住、全屏游戏或锁屏时会自动停止。
- **在应用内获取壁纸。** 从 MotionBGs 搜索并下载，或添加自己的视频。
- **Wallpaper Engine。** 导入你的视频壁纸，并将场景录制成循环视频（没有声音和交互）。录制需要已安装 Wallpaper Engine。
- **自选 FPS。** 可限制为 15、24、30 或 60，也可保持原样。

## 安装

1. 将下载的文件解压到一个固定的文件夹。两个程序必须放在一起。
2. 打开 `marea.exe`，选择一张壁纸。
3. 如需开机自动启用，请在“Ajustes”中打开“Empezar con Windows”。

> [!NOTE]
> 程序没有签名，Windows 可能会发出警告：**更多信息 › 仍要运行**。

有些视频的格式 Windows 无法直接播放（HEVC、VP9）。安装 [ffmpeg](https://ffmpeg.org) 后，Marea 会自动转换。

已在 Windows 11 上测试。应用界面目前只有西班牙语。

## 编译

```
cargo build --release
```

详细信息（英文）： [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## 许可证

[MIT](LICENSE)
