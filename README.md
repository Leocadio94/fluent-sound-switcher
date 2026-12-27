<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/branding/banner-dark.png">
  <img alt="Fluent Sound Switcher: switch audio devices from the tray, a hotkey or a gamepad" src="assets/branding/banner-light.png" width="720">
</picture>

<br>

[![Release](https://img.shields.io/github/v/release/Leocadio94/fluent-sound-switcher?style=flat-square&color=1C7DEB)](https://github.com/Leocadio94/fluent-sound-switcher/releases/latest)
[![License: MIT](https://img.shields.io/github/license/Leocadio94/fluent-sound-switcher?style=flat-square&color=00C6B0)](LICENSE)
[![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white)](#install)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)
[![Fluent 2](https://img.shields.io/badge/Fluent-2-0078D4?style=flat-square)](https://fluent2.microsoft.design/)
[![CI](https://img.shields.io/github/actions/workflow/status/Leocadio94/fluent-sound-switcher/ci.yml?branch=master&style=flat-square&label=CI)](https://github.com/Leocadio94/fluent-sound-switcher/actions/workflows/ci.yml)

<br>

[<img src="https://img.shields.io/badge/Download%20for%20Windows-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Download for Windows" height="40">](https://github.com/Leocadio94/fluent-sound-switcher/releases/latest/download/FluentSoundSwitcher-Setup.exe)

<sub>Windows 10/11 · ~2 MB · free and open source · no account</sub>

**[Features](#features) · [Install](#install) · [Usage](#usage) · [Privacy](#privacy) · [Roadmap](#roadmap) · [Build from source](#build-from-source)**

**English** · [Português (Brasil)](README.pt-BR.md)

<sub>[Website](https://leocadio.dev/en/fluent-sound-switcher/)</sub>

</div>

---

Fluent Sound Switcher changes your default speakers, headset or microphone from
the tray, a global hotkey or a gamepad chord, and lets you mute the mic the same
way. It does what [SoundSwitch](https://github.com/belphemur/soundswitch) does,
with an interface built on Fluent 2 so it fits in with the rest of Windows 11.

It started because of one SoundSwitch bug: in fullscreen apps such as Steam Big
Picture, its notification opened behind the taskbar. Here the switch banner, the
volume display and the mute indicator are drawn above fullscreen games.

<div align="center">

<table>
  <tr>
    <td colspan="2"><img src="docs/screenshots/en/main.png" alt="Main window over a colorful wallpaper, with the Acrylic background: outputs and inputs, the device in use highlighted with its volume slider, favorites starred" width="820"></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/en/settings.png" alt="Settings, General tab: language, theme, title bar, window material" width="400"></td>
    <td><img src="docs/screenshots/en/hotkeys.png" alt="Settings, Shortcuts tab: rebindable keyboard shortcuts for cycling devices, mute and volume" width="400"></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/en/mini-menu.png" alt="Tray quick switch with an Acrylic background: favorite outputs and inputs, the mic mute button and the keyboard hints" width="300"><br><sub>Left-click the tray icon for the quick switch.</sub></td>
    <td align="center"><img src="docs/screenshots/en/tray-menu.png" alt="Tray right-click menu: Open, Settings, Playback devices, Toggle microphone mute with its shortcut, Check for updates, Quit" width="300"><br><sub>Right-click for the app menu.</sub></td>
  </tr>
</table>

</div>

## Features

### Switching

- Star your favorite devices. The tray quick switch and the cycle hotkeys use them, and the main list can show only them.
- Global hotkeys to cycle the output or the input, mute the mic or the output, and change the volume. All of them can be rebound, media keys included.
- Gamepad shortcuts *(off by default)*: hold LB + RB on an Xbox-style controller and press a button, without leaving the game.
- A command-line interface with the same actions (`list`, `switch`, `cycle`, `mute`).
- *(Optional)* Plug in a TV or monitor with audio and it becomes the default output.
- A headset that goes to sleep keeps its star and its place in the cycle, dimmed and marked *Disconnected*. You can also hide disconnected devices altogether.

### Volume and mute

- A volume slider on the device in use, and on any other device with one click.
- Mute the microphone or the output. Mic mute can cover every active microphone at once, and in a Teams meeting it can mute only Teams and show the real meeting state ([details](docs/mic-mute-scope.md)).
- Optionally, mute the mic when the PC is locked, and play a sound when it is muted or unmuted.
- An on-screen mute indicator: always, only when muted, only when live, only in a Teams meeting, or never.
- An on-screen volume display, in the style of the one Windows shows.

### Over fullscreen games

- The mute indicator, the volume display and the switch banner stay on top of fullscreen games without taking focus or clicks. The tray menus open over them too.
- They open on the monitor you are using: the one under the cursor by default, or the primary monitor, or the one with the focused window.
- "Show desktop" (Win+D) does not hide the mute indicator.

### Tray

- Left-click opens a quick switch with your favorites and the mic button, which you can drive from the keyboard. Each of the two tray icons can do something else instead: mute, jump to the next favorite, open the app or open Windows' sound settings.
- Right-click opens a Fluent menu with the app's actions.
- An optional second tray icon shows the current output with the icon Windows uses for it.

### Bluetooth

- Paired Bluetooth audio devices carry a badge and can be connected or disconnected from the app.
- *(Optional)* When you switch away from a Bluetooth device, the app disconnects it.

### Looks like Windows 11

- An Acrylic, Mica, Mica Alt or solid background for the main window, and Acrylic on the tray menus.
- Colors taken from your Windows accent color and updated when you change it, or the standard Fluent blue.
- The app's own title bar, or the system one if you prefer.
- Light and dark themes, in English and Brazilian Portuguese (the tray and notifications too).

### And also

- Switch notifications as a Windows toast, an on-screen banner, a sound, or any mix of them.
- Starts with Windows, minimized to the tray if you want.
- Updates itself. You get a notice, and nothing installs until you click.
- A log file you can open from Settings when something needs reporting.

## Install

**[Download `FluentSoundSwitcher-Setup.exe`](https://github.com/Leocadio94/fluent-sound-switcher/releases/latest/download/FluentSoundSwitcher-Setup.exe)**
and run it. Later versions arrive through the app's own updater.

> [!NOTE]
> The installer is not code-signed yet, so Windows SmartScreen may warn the first
> time. Click **More info → Run anyway**. Signing is on the [roadmap](#roadmap).

<details>
<summary>Other downloads and checksums</summary>

Every build is on the [Releases](https://github.com/Leocadio94/fluent-sound-switcher/releases) page:

- `FluentSoundSwitcher-Setup.exe`: the link above, always the latest version.
- `.msi`: a Windows Installer package, for deployment tools.
- `Fluent.Sound.Switcher_<version>_x64-setup.exe`: one specific version.

Each release has a `SHA256SUMS.txt`. To check a download:

```powershell
(Get-FileHash .\FluentSoundSwitcher-Setup.exe -Algorithm SHA256).Hash
```

</details>

## Usage

### Hotkeys

Defaults, all changeable in Settings → Shortcuts:

| Action             | Shortcut       |
| ------------------ | -------------- |
| Cycle output       | `Ctrl+Alt+F11` |
| Cycle input        | `Ctrl+Alt+F12` |
| Toggle mic mute    | `Ctrl+Alt+M`   |
| Volume up / down   | *(unbound)*    |
| Toggle output mute | *(unbound)*    |

Cycling goes through your favorites in order and wraps around. With no
favorites it uses every active device.

The volume actions start unbound. You can give them the media keys (`VolumeUp`,
`VolumeDown`, `VolumeMute`), but while the app runs Windows no longer sees those
keys, so that choice is left to you.

If another app already owns a shortcut, Windows refuses it, and the Shortcuts tab
lists the ones that did not register.

### Gamepad

Turn it on in Settings → Shortcuts → Gamepad. Hold **LB + RB** on controller 1 and press:

| Action             | Button    |
| ------------------ | --------- |
| Cycle output       | `A`       |
| Cycle input        | `B`       |
| Toggle mic mute    | `X`       |
| Toggle output mute | `Y`       |
| Volume up / down   | `D-pad ↑` / `D-pad ↓` |

<p align="center"><img src="docs/screenshots/en/gamepad.png" alt="Settings, Shortcuts, Gamepad: the on/off switch and the LB + RB chords for each action" width="560"></p>

The Xbox (Home) button cannot be used: Windows keeps it for itself and never
reports it to apps. The app only reads the controller through the official
XInput API, with no hooks, drivers or virtual controllers, so it does not
conflict with Steam Input or anti-cheat software. The other side of that is that
the game also sees the buttons you press. Holding both bumpers is rare in play,
and the whole feature has an off switch.

### Tray

Left-click opens the quick switch (arrows, Enter and Esc work). Right-click
opens the menu: Open, Settings, Playback devices, mute, Check for updates, Quit.

### Command line

The same executable works as a CLI. With a subcommand it does the job and exits
without opening a window:

```powershell
fluent-sound-switcher list [output|input]   # list devices (id, name, * = default)
fluent-sound-switcher switch <id|name>      # set the default device by id or name
fluent-sound-switcher cycle <output|input>  # next favorite
fluent-sound-switcher mute [toggle|on|off]  # microphone mute (default: toggle)
fluent-sound-switcher --version
fluent-sound-switcher --help
```

### Reporting a problem

Settings → General → **Open log folder** opens a rotating log file. The app has
no console window, so that file is the record of what happened. Attach it to the
[issue](https://github.com/Leocadio94/fluent-sound-switcher/issues).

## Privacy

No account, no telemetry, no server. Settings are stored in
`%APPDATA%\com.fluentsoundswitcher.app\config.json`. The app makes two kinds of
network request: the update check against GitHub Releases, and the download of
an update you approved.

Full policy: [leocadio.dev/en/fluent-sound-switcher/privacy](https://leocadio.dev/en/fluent-sound-switcher/privacy)
([português](https://leocadio.dev/fluent-sound-switcher/privacy)).

## Roadmap

Still to come:

- Code signing, to get rid of the SmartScreen warning.
- Package managers: winget first, then Scoop.
- Microsoft Store, which also signs the package.
- Per-app audio profiles *(experimental)*.

Under consideration, nothing decided yet: push to talk, a sound on mute and unmute,
keeping a reconnecting Bluetooth headset from taking over as the default, muting when
the PC locks, and switching to the headset when a Teams meeting starts.

What already shipped, version by version, is in the [CHANGELOG](CHANGELOG.md).

## Build from source

Needs Windows, Node.js, pnpm and the Rust toolchain.

```bash
pnpm install
pnpm tauri:dev      # run the app (Vite + Rust)
pnpm tauri:build    # build the installers (msi + nsis)
```

CI runs these on every push and pull request:

```bash
pnpm lint           # frontend typecheck (tsc --noEmit)
pnpm test           # frontend tests (vitest)
pnpm build          # frontend bundle
cargo fmt   --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test  --manifest-path src-tauri/Cargo.toml
```

How releases and the updater work: [docs/releases.md](docs/releases.md).

## How it works

```mermaid
flowchart LR
    I["Tray · hotkeys · gamepad · CLI"] --> R["Rust backend<br/>(Tauri 2)"]
    U["React + Fluent UI v9<br/>(WebView2)"] <--> R
    R -->|IPolicyConfig| W["Windows Core Audio"]
    W -->|IMMNotificationClient| R
```

| Layer    | Tech                                                            |
| -------- | --------------------------------------------------------------- |
| Shell    | Tauri 2                                                         |
| Frontend | React 19, Vite 6, TypeScript, Fluent UI React v9, react-i18next |
| Backend  | Rust, `windows` crate (Core Audio / COM)                        |
| Config   | Tauri `store` plugin                                            |

Windows has no public API for setting the default audio device. The app uses
`IPolicyConfig`, the undocumented COM interface behind the Sound control panel,
and listens for device changes through `IMMNotificationClient`, so a switch made
anywhere (the app, a hotkey, Windows' own settings) shows up everywhere.

## Credits

The idea comes from [SoundSwitch](https://github.com/belphemur/soundswitch). This
is a separate project and shares no code with it.

## License

[MIT](LICENSE) © Gabriel Leocadio
