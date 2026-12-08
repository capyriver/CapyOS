# CapyOS for Linux — native preview

This is a native Linux app; it does not run the Windows executable through Wine.
The current preview contains a local calculator, notes stored under the user's
XDG data directory, translation sent directly to Google Translate, optional
in-memory clipboard history, and MPRIS media controls. It does not yet have
feature parity with the Windows edition.

## Build

Install stable Rust and the Linux development libraries, then run:

```sh
sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libwayland-dev libssl-dev libdbus-1-dev pkg-config
cargo build --manifest-path linux/Cargo.toml --release
./linux/target/release/capyos-linux
```

The window uses eframe/winit and enables both X11 and Wayland backends. Ubuntu
22.04 x86_64 is the CI build target. Each successful Linux build publishes a
preview AppImage in the [GitHub Actions workflow](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml).
Mark the file executable and run it. AppImages use FUSE on many distributions;
if FUSE is unavailable, run the file with `--appimage-extract-and-run`.

## Feature status

| Feature | Linux preview |
| --- | --- |
| Native desktop window | Implemented |
| Calculator | Implemented; calculations stay local |
| Notes | Implemented; stored locally |
| Translation | Implemented; sends text directly to Google Translate |
| Clipboard history | Optional; text only, not saved to disk, cleared on exit |
| Media controls | MPRIS over the desktop D-Bus session |
| Screen recording, live wallpapers, global shortcut | Not ported yet |
