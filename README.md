# Colorseek

Colorseek is a lightweight Rust desktop color inspector. It follows the mouse cursor and shows the color under the pointer as HEX, RGB, HSL, and HVC code.

## Run

```bash
cargo run
```

## Build

```bash
cargo build --release
```

The release binary is written to `target/release/colorseek`.

## Settings

Open the compact settings panel from the Colorseek system tray menu. Close settings with the `Close` button or `Escape`. Quit from the tray menu, or close Colorseek from its taskbar entry.

- Toggle one or more output formats: HEX, RGB, HSL, HVC.
- Adjust cursor X/Y offset with sliders or numeric inputs.
- Change the copy hotkey by clicking the `Copy` hotkey button and pressing the real key combination. The default is `Control+Alt+KeyC`.
- Enable `Start with computer` to register the current executable for login startup.

Stored hotkey names use the `global-hotkey` format, for example `Control+Alt+KeyC`, `Shift+Alt+KeyQ`, or `Super+Shift+KeyP`.

## Linux Build Dependencies

On Linux/WSL, native GUI and capture crates need development packages for EGL, X11, PipeWire, and libclang. This workspace was verified after installing:

```bash
sudo apt-get install -y libegl-dev libpipewire-0.3-dev libclang-dev
```

Screen capture may still require desktop-session permission on Wayland.
