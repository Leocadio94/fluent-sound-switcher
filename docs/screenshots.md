# Screenshots

The README images live in `docs/screenshots/en/` and `docs/screenshots/pt-BR/`,
with the same five names in each: `main`, `settings`, `hotkeys`, `gamepad` and
`mini-menu`, plus `pt-BR/tray-menu.png` (the right-click menu, captured by
hand, see below). The last set was taken from the installed 0.9.1, dark theme, Acrylic
on, Fluent blue (not the Windows accent), "Favorites only" off.

How they were taken, to keep the next set consistent:

- **Something colorful behind the window.** Acrylic blurs whatever sits behind
  it, so a plain desktop makes it look solid. A borderless full-screen window
  with a blurred gradient went behind the app; the backdrop is part of the look.
- **The window must be in the foreground.** An inactive window drops its Acrylic
  and turns flat grey.
- **Capture from the screen, not with `PrintWindow`.** `PrintWindow` does not
  see the DWM backdrop. Copy the screen rectangle from
  `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` plus a 40 px margin, so
  the rounded corners and the shadow show, from a per-monitor DPI-aware process.
- **Main window size:** 902 × 760 for the Settings shots (the dialog gets its
  full height) and 902 × 540 for the list, so it has no empty space at the bottom.
- **Tray quick switch:** a left-click on the tray icon opens it in the corner,
  against the taskbar. Move it with `SetWindowPos` to an open area before
  capturing. A synthetic right-click on the icon does not open the menu, so
  the right-click menu has to be captured by hand; there is only a pt-BR one.
- **Restart the app after changing language or accent.** The flyout does not
  reload them while it runs (see `pendencias.md`).
- UI Automation does not reach the WebView2 content, so clicks went by screen
  coordinates.
