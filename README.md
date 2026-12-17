# Flick

Flick is a lightweight YouTube client for Linux Wayland desktops. It searches a user-selected Invidious or Piped server, displays video details, and passes a media stream to an installed player. Its interface comes from the Flick app bundled in [pShellMaterial](https://github.com/poopware-laboratories/pShellMaterial/tree/3328ead/src/native).

## Run

Install Rust, `curl`, a video player such as `mpv`, and a sans-serif font. Build and launch Flick from a Wayland session.

```sh
cargo run --release --locked
```

On first launch, enter the base URL of an Invidious or Piped instance you trust. Search for a video, select a result, then choose **Watch** or **Listen** when that stream is available. Playback availability depends on the instance.

For a desktop entry, install the executable, launcher entry, and icon into your user directories.

```sh
install -Dm755 target/release/flick ~/.local/bin/flick
install -Dm644 data/flick.desktop ~/.local/share/applications/flick.desktop
install -Dm644 data/flick.svg ~/.local/share/icons/hicolor/scalable/apps/flick.svg
```

Flick stores its server setting in the app's configuration directory and caches thumbnails separately.

```sh
cargo test --locked
```

Licensed under AGPL-3.0-or-later.
