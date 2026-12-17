# Flick

Flick is a lightweight YouTube client for Linux Wayland desktops. It searches through Invidious, Piped, or directly through YouTube with yt-dlp. It shows video details and passes the selected media stream to an installed player. Its interface comes from the Flick app bundled in [pShellMaterial](https://github.com/poopware-laboratories/pShellMaterial/tree/3328ead/src/native).

## Run

Install Rust, `curl`, a video player such as `mpv`, and a sans-serif font. Build and launch Flick from a Wayland session.

```sh
cargo run --release --locked
```

On first launch, choose a source:

- **Use server** takes the API base URL of an Invidious or Piped instance you trust.
- **Direct YouTube** uses an installed `yt-dlp` executable and sends search and video requests to YouTube. This is an explicit choice in the source picker. Use a current yt-dlp release with its recommended JavaScript runtime if YouTube extraction requires it.

Select a result, then choose **Watch** or **Listen** when that stream is available. If playback is unavailable, **Open in browser** opens the YouTube video. You can change the source from the main screen.

For a desktop entry, install the executable, launcher entry, and icon into your user directories.

```sh
install -Dm755 target/release/flick ~/.local/bin/flick
install -Dm644 data/flick.desktop ~/.local/share/applications/flick.desktop
install -Dm644 data/flick.svg ~/.local/share/icons/hicolor/scalable/apps/flick.svg
```

Flick stores its source setting in the app's configuration directory and caches thumbnails separately.

```sh
cargo test --locked
```

Licensed under AGPL-3.0-or-later.
