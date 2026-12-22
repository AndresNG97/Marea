<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>これは翻訳です。正式な内容は英語版の <a href="README.md">README</a> をご覧ください。</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>リソースをほとんど使わない、Windows 向けの動く壁紙。</b><br>
  Rust で書かれています。
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Windows 版をダウンロード</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">すべてのバージョン</a>
</p>

<img alt="6 つの動く壁紙が並ぶ Marea のライブラリ" src="docs/library.png" width="100%">

## 特長

- **軽い。** 処理はグラフィックカードの動画デコーダーが担当します。常駐するのはトレイの小さなエンジンだけです。
- **見えないときは休む。** ウィンドウに隠れているとき、全画面ゲーム中、画面ロック中は停止します。
- **アプリ内で壁紙を入手。** MotionBGs から検索してダウンロードしたり、自分の動画を追加したりできます。
- **Wallpaper Engine。** 動画の壁紙を取り込み、シーンはループ動画として録画します（音と操作への反応はなし）。録画には Wallpaper Engine のインストールが必要です。
- **FPS を選べる。** 15、24、30、60 に制限するか、元のままにできます。

## インストール

1. ダウンロードしたファイルを、今後も使うフォルダーに展開します。2 つのプログラムは同じ場所に置いてください。
2. `marea.exe` を開いて壁紙を選びます。
3. 起動時に自動で表示するには、「Ajustes」の「Empezar con Windows」をオンにします。

> [!NOTE]
> 署名されていないため、Windows が警告を出すことがあります：**詳細情報 › 実行**。

Windows だけでは再生できない形式（HEVC、VP9）の動画もあります。[ffmpeg](https://ffmpeg.org) が入っていれば Marea が変換します。

Windows 11 で動作を確認しています。アプリの表示は今のところスペイン語のみです。

## ビルド

```
cargo build --release
```

詳細（英語）： [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## ライセンス

[MIT](LICENSE)
