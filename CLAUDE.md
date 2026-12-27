# CLAUDE.md — Fluent Sound Switcher

Guidance for working in this repo. Keep this file fed as the project grows.

## What this is

Windows 11 desktop app to switch the system audio input/output devices, with a
modern **Fluent 2** UI. Functional parity goal with
[SoundSwitch](https://github.com/belphemur/soundswitch), but a UI consistent
with Windows 11 and fixing SoundSwitch pain points (notably the on-screen
notification appearing *behind* the taskbar in fullscreen apps like Steam Big
Picture).

## Stack

- **Frontend**: React 19 + Vite 6 + TypeScript, **Fluent UI React v9**
  (`@fluentui/react-components`), icons via `@fluentui/react-icons`.
- **i18n**: `react-i18next`. Default `pt-BR`, also `en`. Strings in
  `src/i18n/locales/*.json`.
- **Backend**: Rust (Tauri v2). Windows audio via the `windows` crate 0.58
  (Core Audio COM) + `windows-core` 0.58.
- **Tauri plugins**: `store` (config), `global-shortcut`, `notification`,
  `autostart`, `updater` (signed auto-update via GitHub Releases; pubkey in
  `tauri.conf.json`, private key kept outside the repo at `~/.tauri/`), `log`.
- **Why not GPUI or WinUI 3** (native UI, no WebView): evaluated and rejected —
  `docs/decisions/0001-manter-tauri-em-vez-de-gpui.md`, and
  `0002-refinar-o-tauri-e-observar-o-winui.md` for the measurements and what has
  to change first. Re-read both before proposing a UI-framework migration.
- **Package manager**: pnpm. **Identifier**: `com.fluentsoundswitcher.app`
  (config at `%APPDATA%/com.fluentsoundswitcher.app/config.json`).
- **pnpm is pinned by range** in `devEngines.packageManager` (`>=12 <13`,
  `onFail: download`), never by an exact `packageManager`. A pin that differs
  from the global pnpm makes pnpm relaunch the pinned one through a `.cmd` shim,
  and Ctrl+C then hangs the terminal on "Terminate batch job". CI installs pnpm
  and Node with `pnpm/setup@v3`; `pnpm/action-setup@v4` does not read
  `devEngines` and fails without `packageManager`.

## Status

Phases 0–8 and 10–21 done (9 deferred). `0.2.0` added per-device volume, output
mute, volume hotkeys + OSD, multi-monitor placement for the floating windows,
backend translations, logging, CI and the first tests; `0.3.x` added
accent-colour theming (Phase 19), the custom title bar with the system one as an
option (Phase 20) and disconnected devices keeping their place (Phase 21), plus
`pnpm release`. Remaining: code signing (Authenticode cert, removes the
SmartScreen warning), distribution reach (winget, then Scoop; Microsoft Store
signs the MSIX for free) and
per-app profiles (Phase 9, experimental, deferred). The
phase numbering in `CHANGELOG.md` is the source of truth.
What is still open, with the reasoning, is in `docs/pendencias.md`.

## Product site

The landing page and the privacy policy live **outside this repo**, in the
portfolio (`../portfolio-astro`, `src/data/products/fluent-sound-switcher.ts`),
and are published at `leocadio.dev/fluent-sound-switcher/` (pt-BR) and
`/en/fluent-sound-switcher/`.

- **The privacy policy has one source, and it is that data file.** The README
  links to the URL and must not grow a copy of the text — two versions of a
  policy drift, and the published one is what people read.
- Anything the site states about behaviour is a claim to keep true: no
  telemetry, config in `%APPDATA%`, and exactly two network calls (the update
  check and the update download you approve). Changing that in the app means
  changing the policy in the same task.
- The site quotes the version and the feature set by hand: after a release that
  adds or removes a user-visible feature, `meta.version` and the landing copy
  there need the same pass as `README.md` and `README.pt-BR.md` here.

## Commands

```bash
pnpm install        # install JS deps
pnpm tauri:dev      # run the app (Tauri dev, launches vite + rust)
pnpm tauri:build    # production bundle (msi + nsis)
pnpm lint           # tsc --noEmit (frontend typecheck)
# backend checks (what CI runs):
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

## Layout

- `src/` — React frontend.
  - `main.tsx` branches the render on `getCurrentWindow().label`
    (`overlay`/`flyout`/`banner`/`main`) and sets `data-window` on `<html>`.
  - `App.tsx` (main window), `views/` (`DeviceList`, `Overlay`, `Flyout`,
    `Banner`, `SettingsDialog` — a shell over `views/settings/*Tab.tsx`),
    `components/` (`HotkeyInput`, `DeviceRow` shared by the list and flyout).
  - `hooks/` — `useDevices`, `useFavorites`, `useHotkeys`, `useGamepadHotkeys`,
    `useMute`,
    `useMuteIndicator`, `useNotifications`, `useAutoSwitch`, `useGeneral`,
    `useBluetooth` (paired BT audio devices, connect/disconnect),
    `useVolume` (per-device level/mute), `useVolumeOsd`, plus
    `usePersistedConfig` (load/save/apply a settings record) and
    `useTauriEvent` (subscribe for a component's lifetime).
  - `lib/tauri.ts` (invoke wrappers), `lib/config.ts` (store wrapper + types),
    `lib/configSchema.ts` (validation + schema migration),
    `lib/reconcileFavorites.ts` (favorites follow a device across id changes),
    `theme/` (Fluent theme + OS sync), `i18n/locales/*.json`.
  - `styles.css` scopes the transparent/centered aux-window CSS via
    `:root[data-window="…"]` so it doesn't leak into the main window.
- `src-tauri/src/` — Rust.
  - `audio/` — isolated Core Audio module: `enumerator.rs` (list + default
    output), `policy.rs` (`IPolicyConfig` switch), `volume.rs` (endpoint volume
    and mute, any device / either direction), `events.rs`
    (`IMMNotificationClient`), `volume_events.rs`
    (`IAudioEndpointVolumeCallback` on the default output), `bluetooth.rs`
    (paired BT audio devices: list via `BluetoothAPIs`, connect/disconnect via
    the driver's `KSPROPSETID_BtAudio` one-shot property), `mod.rs`
    (`ensure_com`, `cycle_default`), `sessions.rs` (which process is recording;
    per-app volume is not built yet).
  - Windows: `overlay.rs` (mute indicator), `banner.rs` (switch banner),
    `flyout.rs` (tray quick-switch + the right-click menu) — all
    transparent/topmost/click-through;
    `auxwin.rs` holds what the three share (monitor resolution, anchoring, the
    click-through extended style, the direct `SetWindowPos(HWND_TOPMOST)` band
    re-assert); `power.rs` catches resume/session-unlock and re-asserts them, and mutes
    the mic on session lock;
    `shell.rs` keeps the mute overlay immune to "Show desktop" (Win+D).
  - `i18n.rs` — the strings the backend owns (tray menu, notification titles,
    updater messages), keyed off the frontend's `language`.
  - `accent.rs` — the Windows accent colour and the six shades Windows derives
    around it (`UISettings`, WinRT), plus a watcher for the user changing it.
  - `material.rs` — the main window's Mica backdrop (`set_window_material`);
    `resolve` steps a request down to what the Windows build can draw.
  - `tray.rs` (two tray icons: mic + output device, each with a configurable
    left-click action read live from the config), `device_icon.rs` (extract
    the Windows endpoint icon → RGBA), `mute.rs` (central mute state),
    `notify.rs` (toast/banner/sound), `hotkeys.rs` (global shortcuts),
    `gamepad.rs` (XInput polling for gamepad shortcuts),
    `teams.rs` (finds a Teams meeting and reads its mic button),
    `callmute.rs` (mutes Teams through Win+Alt+K and confirms on that button),
    `cli.rs` (subcommands), `config.rs` (reads the store file), `commands.rs`,
    `logging.rs` (log plugin + "open log folder"), `lib.rs` (builder/setup),
    `main.rs` (CLI dispatch then `run`).
- `scripts/` — release helpers used by CI: `check-version.mjs` (tag vs. the
  three version manifests), `release-notes.mjs` (release body from CHANGELOG).
  `render-banners.ps1` renders the README banners in `assets/branding/` from
  their SVGs (run it after editing them; GitHub shows the PNGs because it lacks
  Segoe UI).
- `docs/releases.md` — the release workflow, the updater and its signing key.

## Key technical notes

- Setting the default device is **not** a public API: uses the undocumented COM
  `IPolicyConfig` (CLSID `{870af99c-171d-4f9e-af0d-e63df40c2bc9}`, IID
  `f8679f50-850a-41cf-9c72-430f290290c8`), declared via `#[interface]` — sets all
  three roles. Validated in Phase 1.
- **Bluetooth (`audio/bluetooth.rs`)**: connect/disconnect sends the
  `KSPROPSETID_BtAudio` one-shot property (`KSPROPERTY_ONESHOT_RECONNECT` /
  `ONESHOT_DISCONNECT`) to the device's audio filter via the endpoint's
  `IDeviceTopology` → `IConnector` → `IPart` → `IKsControl` walk (the
  ToothTray approach — Windows' own connect mechanism, and it keeps the
  paired services installed). `BluetoothSetServiceState` is only a fallback:
  its DISABLE *uninstalls* the service, which drops the device out of the
  paired-services list and made reconnection impossible — never make it the
  primary path. Only devices already paired by Windows are managed; pairing
  stays in Windows Settings. Listing filters by **class of device** (audio
  major class/service bits), not by installed services, so a disconnected
  device never vanishes from the list. The connect only works when the device
  is connectable (out of its charging case); a failed connect is silent —
  there is no error the API can report. `BLUETOOTH_ADDRESS.rgBytes` is
  little-endian (`rgBytes[0]` is the *last* pair of the displayed MAC) —
  `mac_bytes` reverses it, validated against the `BTHENUM\DEV_<mac>` instance
  ids. The audio endpoint's property store does **not** expose the pairing
  MAC (`PKEY_Device_InstanceId` is empty for endpoints), so endpoint ↔ paired
  device correlation matches the name inside parentheses of the friendly
  name. The two commands run on `spawn_blocking`. The connect polls the flag
  until it settles (two consecutive reads) and retries the one-shot once —
  devices fresh off a disconnect often swallow the first attempt, which
  looked like "rejection" with a flapping UI. Controls are deduped before
  sending: a headset's render and capture endpoints can resolve to the same
  filter.
- **BT auto-disconnect** (`events.rs::schedule_auto_disconnect`): when the
  default output changes, the *previous* device is disconnected if it was
  Bluetooth and the opt-in `bluetoothAutoDisconnect` config is on. Triggered
  from `OnDefaultDeviceChanged`'s dispatched task, so it covers every switch
  path. The remembered default-output id (`LAST_DEFAULT_OUTPUT`) is seeded at
  startup in `events::start` — without the seed the first switch skips the
  disconnect. Confirmed via the same notify as the switch, but a dedicated
  native-only toast (`notify::device_disconnected`), never the banner/sound.
- **Settle windows** (learned from a recorded flap): both auto-switch
  (`ARRIVAL_SETTLE`, 2 s — re-verify the device is still active before
  grabbing the default) and the auto-disconnect (`DISCONNECT_SETTLE`, 3 s —
  skip if the default flipped back) wait and re-verify. Without them a
  connect handshake turns into switch→revert→disconnect, the app flaps, and
  Windows briefly activates unrelated endpoints (e.g. HDMI) as it reassigns
  the default. The disconnect runs in its *own* dispatched task so the settle
  sleep never delays the tray/volume/mute refreshes.
- `#[interface]`/`#[implement]` macros need `windows-core` as a **direct** dep so
  generated `::windows_core` paths resolve.
- Device monitoring: `IMMNotificationClient` (`audio/events.rs`) registered for
  the process lifetime (leaked, never unregistered). `OnDefaultDeviceChanged`
  (console role) mirrors external changes to the GUI (`device-changed` event),
  refreshes the output tray icon on `eRender` and re-reads the mute state on
  `eCapture` — single chokepoint for any switch (ours/hotkey/CLI/sound-panel).
  Setting the default never loops there (the callback only mirrors). Optional
  auto-switch happens on device arrival.
- **These callbacks run on the Windows audio service's thread**: never block or
  call COM in them. Every handler captures what it needs and hands the work to
  `dispatch()` (a blocking task). `IAudioEndpointVolumeCallback`
  (`volume_events.rs`) follows the same rule.
- `volume_events::rearm` must be called whenever the default *output* changes:
  the callback is bound to one endpoint, so without it the app keeps listening
  to the device the user just moved away from. It also unregisters the previous
  one, so registrations do not pile up.
- The `overlay` window shows two faces, discriminated by `kind` in the
  `overlay-state` payload: the persistent mute indicator and the transient
  volume OSD. They share one window deliberately — four WebView2 instances are
  already alive, and this one is already transparent/topmost/click-through.
- Output tray icon (`device_icon.rs`): reads the endpoint icon-path property
  (best-effort key, `SHDefExtractIconW` → `HICON` → RGBA via GetDIBits, BGRA→RGBA),
  falls back to the app icon.
- The aux windows must be topmost + click-through (`WS_EX_NOACTIVATE |
  WS_EX_TOOLWINDOW`, `set_ignore_cursor_events`, `always_on_top`) so they render
  over fullscreen games — the SoundSwitch fix. Pattern from sibling
  `ponto-app/src-tauri/src/overlay.rs`.
- **To re-assert topmost after the OS dropped it, call `SetWindowPos(HWND_TOPMOST)`
  directly (`auxwin::reassert_topmost`) — never `set_always_on_top(true)`.** tao's
  `set_always_on_top` only calls `SetWindowPos` when its internal `ALWAYS_ON_TOP`
  flag *flips* (`WindowFlags::apply_diff`); because these windows declare
  `alwaysOnTop` at creation the flag is already true, so a later call is a silent
  no-op — exactly when a session unlock has already pulled the window out of the
  topmost band. Use it on every show, retry and recover pass.
- Position them through `auxwin::anchor` / `auxwin::work_area`, never from
  `primary_monitor()`: a secondary monitor can sit at negative coordinates, so
  primary-relative maths puts the window on the wrong screen. The target monitor
  follows the `overlayMonitor` setting (cursor / primary / foreground) and the
  scale factor comes from *that* monitor, not the window.
- **Resume/session-unlock** (`power.rs`): WebView2 suspends its renderer while
  the machine sleeps and only resumes on an invisible→visible transition, but the
  aux windows are usually still shown when it sleeps — so a plain `show()` is a
  no-op and they come back invisible. `power.rs` subclasses the `main` window
  (`SetWindowSubclass`; `WM_POWERBROADCAST` is a broadcast, `WM_WTSSESSION_CHANGE`
  needs `WTSRegisterSessionNotification`) and, after a settle delay, hides and
  re-shows the overlay, re-applies the styles on all three and re-runs
  `mute::refresh` + `volume_events::rearm`. `WM_DISPLAYCHANGE` re-anchors them for
  the dock/resolution case. Don't re-assert `set_ignore_cursor_events` in a retry
  loop: each call flips `WS_EX_LAYERED` and
  a burst races DWM's composition tree (tauri-apps/tauri#15947).
- **"Show desktop" / Win+D** (`shell.rs`): the shell *minimizes* the overlay and
  sends the app no message, so the persistent indicator just vanishes.
  `shell::watch` installs an out-of-context `SetWinEventHook` on
  `EVENT_SYSTEM_MINIMIZEEND` for our own process; when the minimized window is
  the overlay's HWND it calls `ShowWindow(SW_RESTORE)` + `reassert_topmost_hwnd`.
  The hook must be installed on the main thread (that thread's message loop runs
  the callback) and must use raw Win32 — **never** `WebviewWindow::unminimize()`,
  which blocks on a channel the loop only drains after the callback returns, so
  it deadlocks.
- **Aux windows hide through `auxwin::hide_animated`**, never a bare `hide()`:
  it emits `*-leave`, waits `EXIT_MS` and hides only if the window's generation
  counter is unchanged. A new show must bump that counter (the flyout does it in
  `present`) or a pending hide closes the window it just opened. Don't push a
  "hidden" `overlay-state` to hide the overlay; it cancels the exit animation.
  See `docs/visual-windows-11.md`.
- HWND version mismatch: `window.hwnd()` returns a `windows` 0.61 HWND; rebuild as
  our 0.58 HWND with `HWND(raw.0)` (0.58 HWND is `*mut c_void`).
- The `main` window is created with `visible: false` and revealed by the
  `main_window_ready` command that the React root invokes after its first render
  — this is why an autostart at login doesn't flash a window. Whether to stay in
  the tray is decided once in `setup()` (`--autostart` + `startMinimized`) and
  kept as the managed `commands::StartHidden`.
- Updater (`updater.rs`): public repo, so the endpoint is GitHub's
  `releases/latest/download/latest.json` with no token. `check()` only detects
  and emits `update-available`; `install()` (the `install_update` command behind
  the main window's update bar) downloads/installs/restarts. Release must be
  published, not draft/prerelease, or `releases/latest` 404s.
- The backend reads config straight from the store file (`config.rs`) instead of
  IPC, caching the parsed document until the file's mtime moves. The store
  autosaves **asynchronously**, so any setting that must apply immediately is
  passed directly as a command argument (don't re-read the file) — e.g.
  `refresh_mute_indicator`, `update_hotkeys`, `set_device_icon`, `set_language`.
- Dual GUI/CLI binary: `main.rs` parses argv first; `cli::run_if_cli` filters
  `--autostart`, `AttachConsole(ATTACH_PARENT_PROCESS)` for output, returns an
  exit code when a subcommand ran. `#![windows_subsystem = "windows"]` in release.
- WebView2 auto-darkens controls in dark mode; `index.html` + the theme pin
  `color-scheme` to the resolved theme to stop it.
- A `useTauriEvent` handler is registered once, so anything it reads from the
  component closure is frozen at first render. Read changing state through a
  ref (see `useVolume`) or pass it in the deps array.
- The overlay and banner re-emit their payload a few times to cover a frozen
  webview; those retries must check the generation counter, or a burst of
  changes replays every stale state on the way to the last one.
- Never call `save*()` from inside a `setState` updater: updaters must be pure,
  and React 19 runs them twice under StrictMode, which wrote the config (and
  fired the backend command) twice. Use `usePersistedConfig`, or derive the next
  value from a ref.
- `t()` keys are type-checked against `locales/pt-BR.json`
  (`i18n/react-i18next.d.ts`, augmenting **`i18next`** — not `react-i18next`,
  which type-checks fine while doing nothing), and `i18n/localeParity.ts` fails
  the build if en.json drifts from pt-BR's shape.
- Fluent's `MessageBar` sizes its box for two lines even with
  `layout="multiline"`, drawing a third outside the border. Use
  `views/settings/SettingsNotice.tsx` for anything longer.
- Config values are validated on read (`lib/configSchema.ts`) against option
  lists exported from `lib/config.ts`; add a new option to that list, not to a
  second copy in the dropdown.
- The `main` window is declared `decorations: false` and the app draws its own
  caption (`components/TitleBar.tsx`); `titleBarStyle` in the config switches
  back to the system one live via `set_decorations`.
- **The `main` window is `transparent` so Mica can show through.** Never hand
  it a backdrop without going through `material::resolve`: on a build that
  cannot draw it (Windows 10) a transparent window turns invisible, not flat.
  The page paints transparent only when `set_window_material` *reports* a
  material (`translucent` in `App`), never from the stored preference. Light or
  dark comes from the window's theme, not the page's, so `theme/windowChrome.ts`
  pins it to the app preference; drop that and Mica goes dark behind a light UI.
  The OSD, banner and mute indicator stay solid on purpose. See
  `docs/janela-material.md`.
- **Acrylic flyout/menu (`floatingAcrylic`, on by default): the window *is* the card.**
  With no slack, a window a few pixels short makes the page scroll under the
  pointer; `useFlyoutSizing` measures the viewport after every size request and
  asks for the shortfall. Keep both faces on it.
  The DWM backdrop fills the window rectangle and ignores CSS `border-radius`, so
  `flyout::style_window` sizes nothing around the card: the backend sends
  `flush: true`, the page drops its margin/shadow/border/fill and stops adding
  the 16 px shadow allowance to the height it reports, and corners/shadow come
  from DWM (`set_shadow`, `auxwin::round_corners`). No enter/exit animation in
  this mode (the glass cannot follow the content); `dismiss` hides at once. The
  window theme is pinned from the config on each open (`theme_preference`), and
  handed back to the system when Acrylic goes off.
- **Never resize the flyout window after showing it on open.** Windows animates
  the reveal, and a resize in the middle of it is a visible stutter.
  `flyout::open` sends the view while hidden, waits for the page to report the
  height for that `opened` number, places with `auxwin::set_client_rect` (one
  step, hidden frame included) and only then shows. It blocks, and the height
  arrives on the main thread, so never call it from there. See
  `docs/janela-material.md`.
- Window controls called from the webview (`minimize`, `toggleMaximize`,
  `close`, and `data-tauri-drag-region`) need explicit permissions —
  `core:default` does not include them. They live in
  `capabilities/main-window.json`, scoped to `main` alone.
- WebView2 turns a drag region into a real window above the page
  (`DRAG_BAR_WINDOW_CLASS`), so anything clickable inside the caption must
  declare `WebkitAppRegion: "no-drag"` or the clicks never reach the DOM.
- **Do not try to bring back the Windows 11 snap-layouts flyout.** It needs the
  top-level window to answer `WM_NCHITTEST` with `HTMAXBUTTON`, and WRY's child
  windows cover the whole client area and consume the pointer first — measured:
  18 hit tests reached a subclassed window proc from the borders, zero from over
  the maximize button. That is why the "system" title bar option exists.
- The Fluent brand ramp is built from the *seven* shades Windows exposes
  (`theme/accentTheme.ts`), not from the accent hex alone: those are the shades
  the desktop already uses. The ramp only feeds tints and strokes: fills, icons
  and text come from `theme/readableAccent.ts`, which maps the shades like WinUI
  (dark: Light 2 fill, Light 3 text; light: Dark 1, Dark 2) and moves on when one
  misses 3:1 or 4.5:1. So buttons are *not* the exact accent, on purpose. An
  unreadable shade falls back to the default palette. See
  `docs/visual-windows-11.md`.
- `list_devices` returns unplugged and disabled endpoints as well as active
  ones (`state` field), so a sleeping headset keeps its place in the list and
  the cycle order. Anything that acts on a device — switching, cycling, volume —
  must check `is_available()` first; the main list shows an unavailable device
  only when it is a favourite and `hideUnavailableDevices` is off
  (`lib/visibleDevices.ts`). The flyout always hides them.
- A failing `GetState()` maps to `unplugged`, **never** to `active`: during
  topology churn (Bluetooth handshakes) stale COM objects fail that call, and
  treating the failure as active rendered ghost rows — a disabled HDMI output
  flashing into the list as available for the length of the handshake.
- **Favorites are keyed by endpoint id, and Windows changes that id** (driver
  update, USB port change). `favorites.names` records each name so
  `reconcileFavorites` can re-point a gone favorite at its replacement, but
  only for ids `resolve_audio_endpoints` confirms as `notpresent`/`missing`,
  and only from the main window (`useFavorites(devices)`; the flyout calls it
  without, or two windows write over each other). Nothing is written before
  the first read finishes. A single-instance plugin is registered first for the
  same reason: each process caches and rewrites the whole store file. See
  `docs/favoritos-e-ids-de-endpoint.md`.
- Device volume is fetched per device on demand (`useVolume`), never folded into
  `list_audio_devices`: that would activate an `IAudioEndpointVolume` interface
  per endpoint on every refresh, and the list refetches on each
  `device-changed`. Slider writes are debounced (~40 ms).
- **Build profile** (`docs/build-profile.md`): the lib is `crate-type =
  ["rlib"]` on purpose — the template's `staticlib`/`cdylib` are mobile-only
  and wrote a 1.15 GB `.lib` per build. `[profile.dev]` keeps line tables only
  (deps without debuginfo). Don't restore either "to match the template".
- **Logging**: the GUI build is `windows_subsystem = "windows"`, so nothing
  printed reaches a console — always use `log::` (never `println!`/`eprintln!`)
  and read the rotating file via Settings → General → "Abrir pasta de logs".
  Keep `let _ =` only where a failure is genuinely benign.
- Hotkey registration can fail (another app owns the combo). `register_with`
  returns the failures instead of swallowing them; `update_hotkeys` forwards
  them so the settings UI can warn. Never report a binding as applied without
  checking.
- **Mic mute scope** (`mute::toggle_mic` is the one toggle inside the app —
  hotkey, tray, gamepad and the UI command all go through it; the CLI is a
  separate process and does not update the tray): `micMuteAllDevices` mutes every
  active capture endpoint; `micMuteCallShortcut` mutes only Teams during a Teams
  meeting. Both are re-read from the config. `set_mute` resolves by id and ignores
  the flow, so anything that targets an arbitrary id must check it is a capture
  endpoint first (`audio::set_capture_mute`) or it mutes a speaker. The call
  shortcut is the one place the app injects input, deliberately opt-in; the
  gamepad poller still never does. See `docs/mic-mute-scope.md`.
- **The mic has two mutes during a Teams meeting** (`mute::MicState`: `windows` and
  `teams`). `mute::current` is what the user sees, muted if *either* is; anything
  that writes to an endpoint must use `mic_state().windows`, or a Teams mute
  sticks to the device after the meeting. `callmute.rs` works towards a target:
  never send the chord without re-reading the state after the keys are up, and
  never reopen Windows before the button confirms. The button's text names the
  *next* action and is matched by whole words ("desativar" contains "ativar").
  `mute::publish_mic` must not hold a lock: it waits on the main thread. Teams opens
  the Windows mute by itself when a call starts with its mic open, so a mute read
  while joining is not the user's choice (`mute::was_opened_elsewhere`). Wrap any
  new code that changes a mic endpoint in `mute::begin_change`.
- **Locking the PC** (`micMuteOnLock`, `mute::mute_on_lock`) mutes in Windows even
  during a Teams meeting: injected keys do not reach Teams from a locked session.
  Unlocking must never reopen the mic, and while locked nothing may
  (`mute::is_held`): any new code that opens it has to check that. The mute sound
  (`micMuteSound`) follows the *shown* state in `mute::update_mic`; code that only
  *reads* the state goes through `learn_windows`, or it plays for nothing.
- **The flyout window lives suspended between opens and never sees a setting
  or favorite changed in the main window.** Whatever it reads from the config
  must reload on the `flyout-opened` event (`useFavorites`; `usePersistedConfig`
  exposes `reload`), or the stale value shows until the app restarts. The
  language, theme and accent of all three aux windows are re-read by
  `AuxWindow` (`main.tsx`) on each window's show event (`SHOWN_EVENT`); the
  flyout's is `flyout-view`, because `flyout-opened` is not sent for the
  right-click menu.
- **Tray right-click menu**: there is no native menu attached to the trays. A
  right-click calls `flyout::show_menu`, which reuses the flyout window (a fifth
  WebView2 was not worth it) with `Anchor::Cursor` instead of `Anchor::Corner`;
  the frontend (`FlyoutHost` → `TrayMenu`) picks its face from the `flyout-view`
  event, which the backend sends on **every** open because the suspended webview
  cannot know which face it was left on. The labels come from
  `tray::menu_entries` so `i18n.rs` stays the only owner of the tray strings,
  and an entry goes back through `tray_menu_action` → `tray::run_menu_action`.
  Adding an entry means touching those two plus the icon map in `TrayMenu.tsx`.
  The click position is the tray event's physical `position`; place it with
  `menu_origin` (tested), never from the window's own scale.
- **Holding a volume hotkey repeats it** (`hotkeys::hold_volume`). The OS
  reports a held shortcut as one press (`MOD_NOREPEAT`) plus a separate release
  (polled every 50 ms by `global-hotkey`), so the repeat loop lives in our code,
  cancelled by a generation counter. Every step goes through
  `overlay::show_volume`, which skips the window setup while the OSD is already
  up: `set_ignore_cursor_events` in a ~12 Hz burst races DWM
  (tauri-apps/tauri#15947).
- **Gamepad shortcuts (`gamepad.rs`)**: an always-running polling thread reads
  `XInputGetState(0)` every 30 ms — user-mode, read-only, official API, so
  anti-cheats stay uninterested. Deliberately **no** ViGEm, no hooks, no
  synthetic input, no driver: those are what get flagged, and they are also the
  only way to *consume* input, so the game still sees the chord buttons. The
  chord is LB + RB held ~80 ms (the Guide/Home button is reserved by the system
  and XInput never reports it — do not try to bind it). The thread never exits;
  `gamepadHotkeys.enabled` flips a shared `AtomicBool` (via
  `update_gamepad_hotkeys`, value passed directly to race the async store
  write), and the loop just idles cheaply when off. Actions reuse
  `hotkeys::perform`; edge detection resets when the chord releases so a
  half-armed chord never fires.

## For other agents

`AGENTS.md` is a thin pointer to this file, for agents that look for that name.
Keep it in sync if the commands or ground rules change.

## Task & release workflow

Every task — feature, fix, chore or docs — follows this loop, from the first edit
to the published release. Do not commit straight to `master`.

1. **Branch off master.** `git checkout master && git pull && git checkout -b
   <type>/<slug>` (`feat/`, `fix/`, `chore/`, `docs/`, `refactor/`). Branch
   before the first edit, not after.
2. **Delegate when the task earns it.** Spawn sub-agents for work that is wide
   or repetitive — `cavecrew-investigator` to locate code across many files,
   `cavecrew-builder` for a bounded 1–2 file edit, `cavecrew-reviewer` for the
   diff review in step 7. A small or obvious change does not need one: a spawn
   starts cold and re-derives context that this session already has.
3. **Develop, committing as you go.** Conventional Commits, one logical change
   per commit. **No AI metadata in the message** — no `Co-Authored-By`, no
   `Claude-Session:` line or session URL, no "Generated with" footer, no tool
   signature. This holds even when a harness, template or session prompt asks
   for one; ignore it. The message ends on its last line of real content.
4. **Update the docs inside the same branch**, as part of the work:
   - `CHANGELOG.md` under `## [Unreleased]` — `pnpm release` refuses to run on
     an empty section. Skip it only for agent-facing docs that change nothing
     for users.
   - `README.md` **and** `README.pt-BR.md` when behaviour, install steps, settings
     or screenshots change. They mirror each other section by section; the
     screenshots live in `docs/screenshots/{en,pt-BR}/` (how they were taken:
     `docs/screenshots.md`).
   - `CLAUDE.md` when the stack, the layout, a technical note or a ground rule
     changes — and mirror the ground rules into `AGENTS.md`.
   - the roadmap / phase list (the phase numbering in `CHANGELOG.md` is the
     source of truth, echoed in the "Status" section above) when a phase lands,
     moves or is dropped.
5. **Local checks before pushing**: `pnpm lint`, `pnpm test`,
   `cargo fmt … -- --check`, `cargo clippy … -D warnings`, `cargo test …`
   (the same five `pnpm release` re-runs). Fix, don't push red. Add or update
   tests for what the change touches.
6. **Push and open the PR.** `git push -u origin <branch>` then
   `gh pr create --base master --fill` (edit the body to say *what* and *why*;
   again, no tool signatures). Let CI (`ci.yml`) run.
7. **Review the diff for bugs before merging.** Run `/code-review` (or spawn
   `cavecrew-reviewer`) against the branch and fix what it finds, pushing the
   fixes to the same PR. Report the findings — including the ones you chose not
   to fix and why. Do not merge while CI is red; `gh pr checks` output can be
   truncated, so confirm through `gh api` check-runs when in doubt.
8. **Merge into master.** `gh pr merge --squash --delete-branch` once CI is
   green and the review is clean. Then `git checkout master && git pull`.
9. **Cut the release** from `master`: `pnpm release <x.y.z>`. Pick the bump by
   impact — **patch** for fixes, docs and internals, **minor** for a new
   user-visible feature, **major** for a breaking change or a config migration
   users cannot roll back. Use `--dry-run` first when unsure. The script runs the
   checks, bumps the three manifests, closes the CHANGELOG section, commits, tags
   and pushes; the tag triggers the release workflow, which publishes to every
   installed copy through the updater.

Confirm with the user before step 8 and step 9 — a merge and a published release
are both outward-facing and hard to undo. Steps 1–7 need no check-in. A release
is not mandatory for every branch: batch several merged PRs into one release when
none of them is urgent.

Small exception: a one-line typo or a docs-only touch may skip the PR, but still
gets its own branch and commit.

## Working style

- Phased iterations. One phase per iteration, commit at the end of each.
- Update `CHANGELOG.md` per phase and keep this file current.
- App icons live in `src-tauri/icons/`, generated from `icons/logo.svg` via
  `pnpm tauri icon icons/logo.svg` (regenerate after editing the SVG). The tray
  mic-state icons (`mic-on.png`/`mic-off.png`) are separate and hand-made.
