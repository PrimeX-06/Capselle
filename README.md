# Capselle

![Capselle logo](assets/capselle-logo.png)

Capselle makes **Caps Lock a temporary keyboard layer** for cursor movement, text selection, and editing without reaching for the arrow keys. Hold Caps Lock to use the layer; tap it to toggle Caps Lock as usual. Capselle is a native Windows application written in Rust.

## Features

- Use compact key clusters to move the cursor and select text.
- Choose the **Default** or **Vim** preset, then save your own mappings in a custom profile.
- Record key combinations, define custom Caps-triggered output, and see mapping conflicts before saving.
- Undo and redo key edits; import and export custom profiles as TOML files.
- Follow the Windows theme and accent color, with optional Acrylic, Mica, or Mica Alt window materials.
- Keep Capselle in the system tray when you want mapping to continue after closing the window.

## Get Capselle

Download **capselle-windows-x86_64.exe** from the [latest release](https://github.com/PrimeX-06/Capselle/releases/latest) for Windows 11, 64-bit. Run the executable directly; no installer is required. Each release includes a `SHA256SUMS` file for verifying the download.

### Source build requirements

- Windows 11, 64-bit
- A stable Rust toolchain with Rust 2024 edition support
- Visual Studio C++ Build Tools with the MSVC x64 toolchain and Windows SDK

### Build and run

From the repository directory, run:

```powershell
cargo build --locked --release -p capselle
.\target\release\capselle.exe
```

Capselle starts the keyboard mapper before opening its settings window.

## Default shortcuts

“Caps” below means the configured layer key, which is Caps Lock by default.

| Action | Default | Vim |
| --- | --- | --- |
| Move up, left, down, right | `Caps + I/J/K/L` | `Caps + K/H/J/L` |
| Select while moving | `Caps + E/S/D/F` | `Caps + Shift + K/H/J/L` |
| Send Enter | `Caps + Space` | `Caps + Space` |
| Delete the current line | `Caps + Backspace` | `Caps + Backspace` |
| Clear the document | `Caps + Alt + Backspace` | `Caps + Alt + Backspace` |

You can change or clear shortcuts in **Key Editor**. In **Custom Mapping**, choose a Caps-layer trigger and the key combination Capselle should send. Built-in presets stay read-only; saving an edit creates a custom profile based on the selected preset.

Capselle can also swap the standalone Caps Lock and Esc taps in Settings. With this option enabled, tapping Caps Lock while holding modifiers sends the matching modified Esc chord, such as `Ctrl + Caps Lock` sending `Ctrl + Esc`. When swapping is off, Settings can optionally suppress modifier + Caps Lock combinations. Holding Caps Lock for the navigation layer never toggles Caps Lock.

## Mapping, tray, and permissions

Capselle processes keyboard input locally. It runs at your current Windows privilege level by default. If you need mappings inside applications running as administrator, enable **Administrator Agent** in Settings; Windows will ask for consent. Login startup and **Close to tray** are off by default.

Closing the window exits Capselle and stops mapping unless **Close to tray** is enabled. When Capselle is in the tray, choose **Exit** to stop mapping and quit.

Capselle cannot remap input on Windows secure desktop screens, including sign-in and UAC prompts.

## Settings and profiles

Settings and custom profiles are stored under `%APPDATA%\Capselle`. Profiles can be renamed, deleted, imported, or exported from the app. Invalid settings or conflicting mappings leave the last valid mapping active.

## License

Capselle is licensed under [Apache License 2.0](LICENSE).
