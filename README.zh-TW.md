<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>本文為翻譯，請以英文版 <a href="README.md">README</a> 為準。</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>幾乎不佔用資源的 Windows 動態桌布。</b><br>
  以 Rust 撰寫。
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ 下載 Windows 版</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">所有版本</a>
</p>

<img alt="Marea 的桌布庫，包含六張動態桌布" src="docs/library.png" width="100%">

## 功能

- **輕量。** 由顯示卡的影片解碼器負責運算，常駐的只有系統匣中的一個小引擎。
- **看不見時就休息。** 被視窗遮住、全螢幕遊戲或鎖定畫面時會自動停止。
- **在應用程式內取得桌布。** 從 MotionBGs 搜尋並下載，或加入自己的影片。
- **Wallpaper Engine。** 匯入你的影片桌布，並將場景錄製成循環影片（沒有聲音與互動）。錄製需要已安裝 Wallpaper Engine。
- **自選 FPS。** 可限制為 15、24、30 或 60，也可保持原樣。

## 安裝

1. 將下載的檔案解壓縮到固定的資料夾。兩個程式必須放在一起。
2. 開啟 `marea.exe`，選擇一張桌布。
3. 若要開機自動啟用，請在「Ajustes」中開啟「Empezar con Windows」。

> [!NOTE]
> 程式沒有簽章，Windows 可能會顯示警告：**其他資訊 › 仍要執行**。

有些影片的格式 Windows 無法直接播放（HEVC、VP9）。安裝 [ffmpeg](https://ffmpeg.org) 後，Marea 會自動轉換。

已在 Windows 11 上測試。應用程式介面目前只有西班牙文。

## 編譯

```
cargo build --release
```

詳細資訊（英文）： [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## 授權條款

[MIT](LICENSE)
