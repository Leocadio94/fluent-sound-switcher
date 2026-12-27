# Releases and auto-update

How a version gets from `master` to every installed copy. The day-to-day loop
(`pnpm release <x.y.z>`) is in `CLAUDE.md`; this file covers what happens after
the tag.

## Cutting it from a worktree

`master` can only be checked out in one worktree. `pnpm release` also runs from any
other branch, or a detached HEAD, that sits exactly on `origin/master`
(`git switch --detach origin/master`). It pushes the release commit to `master`; the
worktree that has `master` checked out needs a `git pull` afterwards.

## The release workflow

Pushing a `v*` tag (e.g. `v0.9.1`) runs [release.yml](../.github/workflows/release.yml).
It checks the tag against the three version manifests, runs the CI checks, builds
the installers and publishes a GitHub Release with:

- the signed update artifacts and `latest.json`;
- release notes taken from `CHANGELOG.md`;
- `SHA256SUMS.txt`;
- `FluentSoundSwitcher-Setup.exe`, a copy of the installer under a name that
  never changes, so the README's download link always points at the latest build.

## Auto-update

The app uses `tauri-plugin-updater`. The repository is public, so the updater
needs no token or proxy and fetches:

```
https://github.com/Leocadio94/fluent-sound-switcher/releases/latest/download/latest.json
```

The public key is in `tauri.conf.json`; CI signs the artifacts with the matching
private key.

**The release must be published, and not as a prerelease.** GitHub leaves drafts
and prereleases out of `releases/latest`, so either one makes every client's
update check return 404. `v0.1.1` and `v0.1.2` sat as drafts and broke every
update check until they were published by hand. That is why the workflow takes
the release out of draft in a step of its own: `tauri-action` reuses an existing
release for a tag and does not promote it.

In the app:

1. A silent check runs at startup, retried a few times while the network comes
   up at login. It also runs from the tray's **Check for updates** and from the
   button in Settings → Support, which shows the running version.
2. A newer version only produces a notification: a toast and an update bar in the
   main window.
3. **Update now** downloads, installs and restarts. Installing always waits for
   the user, because the Windows installer closes the running app.

## Signing key (one-time setup)

The private key lives outside the repo, at `~/.tauri/fss-updater.key`. CI reads
it from a repository secret:

```bash
gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/fss-updater.key
# the key has an empty password, so no password secret is needed
```

To rotate it, run `pnpm tauri signer generate -w ~/.tauri/fss-updater.key -f`,
update `plugins.updater.pubkey` in `tauri.conf.json` and set the secret again.

This key only signs updates. Authenticode code signing, which would remove the
SmartScreen warning, needs a paid certificate and is still open (see
`pendencias.md`).
