<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Português (Brasil)</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><sub>Esta é uma tradução; a referência é o <a href="README.md">README</a> em inglês.</sub></p>

<p align="center"><img alt="" src="assets/marea.png" width="96"></p>

<h1 align="center">Marea</h1>

<p align="center">
  <b>Papéis de parede animados para Windows que quase não consomem recursos.</b><br>
  Escrito em Rust.
</p>

<p align="center">
  <a href="https://github.com/AndresNG97/Marea/releases/latest/download/Marea-windows-x64.zip"><b>⬇ Baixar para Windows</b></a> (x64) · <a href="https://github.com/AndresNG97/Marea/releases">Todas as versões</a>
</p>

<img alt="A biblioteca do Marea com seis papéis de parede animados" src="docs/library.png" width="100%">

## O que faz

- **Leve.** Quem trabalha é o decodificador de vídeo da placa de vídeo. Só um pequeno motor fica aberto na bandeja.
- **Descansa quando não aparece.** Para atrás das janelas, em jogos em tela cheia e com a sessão bloqueada.
- **Papéis de parede dentro do app.** Busque e baixe do MotionBGs ou adicione seus próprios vídeos.
- **Wallpaper Engine.** Traz seus papéis de parede em vídeo e grava as cenas em loop, sem som nem interação. Para gravar, é preciso ter o Wallpaper Engine instalado.
- **Os FPS que você quiser.** Limite a 15, 24, 30 ou 60, ou mantenha o original.

## Instalar

1. Descompacte o download em uma pasta fixa. Os dois programas precisam ficar juntos.
2. Abra `marea.exe` e escolha um papel de parede.
3. Para tê-lo sempre ao ligar, ative “Empezar con Windows” em “Ajustes”.

> [!NOTE]
> O programa não é assinado e o Windows pode avisar: **Mais informações › Executar assim mesmo**.

Alguns vídeos usam formatos que o Windows não reproduz sozinho (HEVC, VP9). Com o [ffmpeg](https://ffmpeg.org) instalado, o Marea os converte.

Testado no Windows 11. Por enquanto, o app está só em espanhol.

## Compilar

```
cargo build --release
```

Mais detalhes (em inglês) em [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Licença

[MIT](LICENSE)
