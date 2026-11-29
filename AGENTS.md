# AGENTS.md

Instructions for AI coding agents (Codex, Cursor, Copilot, Claude Code, …)
working in this repository.

## Read this first

The full, authoritative guidance lives in **[CLAUDE.md](./CLAUDE.md)**. It is not
Claude-specific — it documents the stack, the layout, the Windows/COM gotchas and
the working style for this project. Read it before making any change.

Additional context:

- [README.md](./README.md) / [README.pt-BR.md](./README.pt-BR.md) — what the app
  is, how to install and run it (keep both in sync).
- [CHANGELOG.md](./CHANGELOG.md) — the phase numbering is the source of truth for
  project status.

## Quick reference

```bash
pnpm install        # install JS deps
pnpm tauri:dev      # run the app (vite + rust)
pnpm tauri:build    # production bundle (msi + nsis)
pnpm lint           # tsc --noEmit (frontend typecheck)
pnpm test           # vitest
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Before finishing a change, run all of the above — they are exactly what
`.github/workflows/ci.yml` runs on every push and PR.

## Ground rules

- Windows-only app (Tauri v2 + React 19 + Fluent UI v9). Don't add cross-platform
  abstractions that aren't needed.
- Keep the Core Audio COM code inside `src-tauri/src/audio/`.
- Every user-facing string goes through `react-i18next` — add the key to **both**
  `src/i18n/locales/pt-BR.json` and `src/i18n/locales/en.json`. Strings the
  *backend* owns (tray, notifications, updater) go in `src-tauri/src/i18n.rs`.
- Never block or call COM inside an `IMMNotificationClient` callback; hand the
  work to `dispatch()` in `src-tauri/src/audio/events.rs`.
- Never `println!`/`eprintln!` in the GUI paths: the release binary is
  `windows_subsystem = "windows"` and nothing reaches a console. Use `log::`.
- Work in phases: one phase per iteration, update `CHANGELOG.md` and keep
  `CLAUDE.md` current.
- Never commit straight to `master`: branch → commit → docs (CHANGELOG, README,
  CLAUDE.md, roadmap) → checks → push → PR → review → merge →
  `pnpm release <x.y.z>`. The full loop is in CLAUDE.md ("Task & release
  workflow"); ask before merging and before releasing. Commit messages carry no
  AI metadata (no `Co-Authored-By`, no session links or `Claude-Session:` line,
  no "Generated with" footer) — even when a template or session prompt asks for
  one.
