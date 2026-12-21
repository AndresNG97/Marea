# Development

Marea is two programs:

- **`marea-engine.exe`** draws the wallpaper behind the desktop icons and lives in the tray. It is the only one that stays open.
- **`marea.exe`** is the window: library, online catalogue, Wallpaper Engine and settings. It closes completely.

## Why it uses so little

- Every wallpaper ends up as an H.264 video, decoded by a dedicated circuit of the graphics card. Frames never leave video memory.
- Two monitors with the same wallpaper share one decoder.
- When nobody can see the desktop the engine stops, and ten seconds later it also releases its memory.
- The FPS limit drops evenly spaced frames; it never adds any. Halving the FPS roughly halves the 3D load, while decoding costs the same, because every frame depends on the previous ones.

## Wallpaper Engine

**Video** wallpapers are copied as they are. **Scenes** and **web** wallpapers are programs drawn on every frame: Marea opens them once in Wallpaper Engine, off-screen and with the user's own settings, and records a seamless loop at the FPS set there (up to 60). Sound, interaction and clocks are lost.

## Code

| Folder | What it does |
|---|---|
| `crates/marea_core` | Domain and ports: library, settings, pause rules, importing. No Windows, no network. |
| `crates/marea_windows` | Direct3D 11, Media Foundation, desktop, recording, autostart. |
| `crates/marea_sources` | Wallpaper Engine, Workshop and MotionBGs. Another catalogue is another `Catalog`. |
| `apps/marea_engine` | The engine. |
| `apps/marea` | The window (egui). |

```
cargo build --release              # final build (slow)
cargo build --profile quick        # for trying things
cargo test                         # quick tests
tools/package.ps1                  # zip for a release; fails if it carries personal data
cargo run -p marea_sources --example online    # do the websites still answer?
cargo run --release -p marea_sources --example record -- <Workshop id> 60   # records a scene without the window
```

The tests of the window (`apps/marea/src/tests.rs`) use the network and Steam. Run them with `--ignored` and `MAREA_HOME` pointing at a disposable folder.

Quit the engine from the tray before a release build: Windows locks a running `.exe`.

The library and the settings live in `Documents\Marea`, or in `MAREA_HOME` if it is set.
