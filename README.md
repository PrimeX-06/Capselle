# Capselle

![Capselle logo](assets/capselle-logo.png)

Capselle turns Caps Lock into a temporary layer for cursor movement, text selection, editing, and window controls. Hold Caps to use the layer. Tap it to use the configured Caps Lock action. Capselle is a native Rust application for Windows 11.

## Download

Download **capselle-windows-x86_64.exe** from the [latest release](https://github.com/PrimeX-06/Capselle/releases/latest). Run the file directly. No installer is required. Releases include **SHA256SUMS** so you can verify the download.

## Keyboard layer

Choose the built-in **Default** or **Vim** preset. Both presets are read-only. Editing a preset creates a custom profile.

| Action | Default | Vim |
| --- | --- | --- |
| Move up, down, left, right | `Caps + I/K/J/L` | `Caps + K/J/H/L` |
| Select while moving | `Caps + E/D/S/F` | `Caps + Shift + K/J/H/L` |
| Send Enter | `Caps + Space` | `Caps + Space` |
| Delete the current line | `Caps + Backspace` | `Caps + Backspace` |
| Clear the document | `Caps + Alt + Backspace` | `Caps + Alt + Backspace` |

“Caps” means the configured layer trigger, which is Caps Lock by default.

## Window operations

Both presets include these mouse gestures:

| Gesture | Result |
| --- | --- |
| Hold Caps and drag with the left button | Move the window under the pointer |
| Hold Caps and drag with the right button | Resize the window |
| Hold Caps and scroll up or down | Adjust the foreground window’s opacity |

The Windows accent outline marks windows being moved or resized. **Key Editor → Window operations** also offers toggle always on top, minimize, maximize or restore, snap left or right, move between monitors, and keyboard shortcuts for opacity. These optional keyboard shortcuts start unassigned. A pinned window keeps the accent outline until you toggle it off. The outline follows the window and hides while it is minimized.

The shortcut recorder recognizes the middle mouse button. You can assign **Caps + middle button** to **Toggle always on top**.

## Customize keys

In **Key Editor**, select an action and record a keyboard shortcut. For window operations, record the modifier prefix shown in the editor. You can use Caps, Ctrl, Shift, Alt, and Win. Clear a shortcut to leave the action unassigned.

In **Custom Mapping**, choose a Caps-layer trigger and the key combination Capselle sends. Save custom profiles, undo or redo edits, and import or export profiles as TOML.

Settings can use one physical key or a modifier combination plus one key as the Caps trigger, for example `Ctrl + Space`. The required modifiers pass through to Windows. Capselle intercepts the trigger key when those modifiers are held. Tapping the trigger runs the configured Caps tap action. Releasing a required modifier ends the layer. Actions do not inherit the trigger modifiers, so `Ctrl + Space + J` sends Left.

Caps Lock and Escape swapping and modified Caps Lock suppression are available when Caps Lock is the single-key trigger.

## Settings and privacy

Capselle starts the keyboard mapper before opening Settings. The interface is available in English, Simplified Chinese, Traditional Chinese for Hong Kong and Taiwan, Japanese, Spanish, French, German, and Korean.

Keyboard input is processed locally. Capselle runs at your current Windows privilege level. **Administrator Agent** can enable mappings in applications running as administrator and requires Windows consent. Startup at login and **Close to tray** are off by default. Closing the window exits Capselle unless **Close to tray** is enabled. Choose **Exit** from the tray menu to stop mapping and quit.

Capselle cannot remap input on secure desktop screens such as the Windows sign-in and UAC screens. **Disable shortcuts in full screen** is off by default; when enabled, Capselle passes keyboard input through while the foreground window covers its monitor. Settings and custom profiles are stored under `%APPDATA%\Capselle`. Invalid settings or conflicting mappings leave the last valid mapping active.

## Build from source

Build requirements are Windows 11 x64, a Rust toolchain with Rust 2024 edition support, and Visual Studio C++ Build Tools with the MSVC x64 toolchain and Windows SDK.

From the repository directory, run:

```powershell
cargo build --locked --release -p capselle
.\target\release\capselle.exe
```

## License

Capselle is licensed under the [Apache License 2.0](LICENSE).
