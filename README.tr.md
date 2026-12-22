<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <b>Türkçe</b>
</p>

<p align="center"><sub>Bu bir çeviridir; esas alınan metin İngilizce <a href="README.md">README</a> dosyasıdır.</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Windows için neredeyse hiç kaynak harcamayan hareketli duvar kâğıtları.</b><br>
  Rust ile yazıldı.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Windows için indir</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">Tüm sürümler</a>
</p>

<img alt="Altı hareketli duvar kâğıdıyla Marea kitaplığı" src="docs/library.png" width="100%">

## Neler yapar

- **Hafif.** İşi ekran kartının video çözücüsü yapar. Açık kalan tek şey sistem tepsisindeki küçük bir motordur.
- **Görünmediğinde dinlenir.** Pencerelerin arkasında, tam ekran oyunlarda ve ekran kilitliyken durur.
- **Duvar kâğıtları uygulamanın içinde.** MotionBGs’de arayıp indirin veya kendi videolarınızı ekleyin.
- **Wallpaper Engine.** Video duvar kâğıtlarınızı aktarır, sahneleri ses ve etkileşim olmadan döngü olarak kaydeder. Kayıt için Wallpaper Engine kurulu olmalıdır.
- **İstediğiniz FPS.** 15, 24, 30 veya 60 ile sınırlayın ya da özgün hâlini koruyun.

## Kurulum

1. İndirilen dosyayı kalıcı bir klasöre çıkarın. İki program bir arada durmalıdır.
2. `marea.exe` dosyasını açın ve bir duvar kâğıdı seçin.
3. Her açılışta gelmesi için “Ajustes” bölümünde “Empezar con Windows” seçeneğini açın.

> [!NOTE]
> Program imzalı olmadığı için Windows uyarı gösterebilir: **Ek bilgi › Yine de çalıştır**.

Bazı videolar Windows’un kendi başına oynatamadığı biçimlerdedir (HEVC, VP9). [ffmpeg](https://ffmpeg.org) kuruluysa Marea bunları dönüştürür.

Windows 11’de denendi. Uygulama şimdilik yalnızca İspanyolca.

## Derleme

```
cargo build --release
```

Ayrıntılar (İngilizce): [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Lisans

[MIT](LICENSE)
