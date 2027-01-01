# Packaging

One build makes every download. CI (`ci.yml`) and releases (`release.yml`) both call `build.yml`, so a release ships what CI already installed, started, updated and removed on each system.

| Download | Built by | Notes |
| --- | --- | --- |
| `learn-to-fly-2-windows-x64.exe` | `windows/package.ps1` | One file. The C runtime is linked in. |
| `learn-to-fly-2-macos-universal.zip` | `macos/package.sh` | `Learn to Fly 2.app` for Apple silicon and Intel, macOS 11 or later, ad-hoc signed. |
| `learn-to-fly-2-linux-x64.tar.gz` | `linux/package.sh` | Built in Ubuntu 22.04, so it needs glibc 2.35 or later. |
| `SHA256SUMS` | `build.yml` | The installers and the game check it. |
| `VERSION` | `release.yml` | Tells running games what the newest version is. |

Names never include the version, so `https://github.com/CaminoPresley/learn-to-fly-2/releases/latest/download/<name>` always works.

Linux gets a `.tar.gz` because browsers save downloads without permission to run, and GNOME then refuses to open an AppImage. Files extracts the archive on a double-click and keeps that permission, so the game inside opens on a double-click too. This was tested with GNOME Files on Ubuntu 24.04 and Fedora.

## Release

1. Set `version` in `rust-port/Cargo.toml`, run `cargo check` in `rust-port` to update `Cargo.lock`, and merge both to `main`.
2. Tag that commit and push the tag:

   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

The release workflow stops if the tag and the version differ. It publishes only after every build and test passes. If publishing itself fails, delete the draft release, if there is one, and re-run the job.

## Updates

With **Automatic updates** on, the game asks GitHub for `VERSION` when it starts. If that is newer, it downloads the package, checks it against `SHA256SUMS`, starts it with `--version` to see that it runs on this computer, and replaces itself. The new version runs from the next start. With the option off, it does so only when the player chooses **Check for updates**. The code is in `crates/updater`.

So every release reaches players by itself. Only builds from the scripts here do this, because they set `LTF_PACKAGED`; `cargo run` never replaces itself. `LTF_UPDATE_URL` names another server to ask, laid out like `releases/` on GitHub.

## Require CI

Require the check named `CI passed`. It reports on every pull request, including those that skip the build because they don't touch the game.

## Test the installers without a release

Build the package for your system with its script above. Then run `packaging/test-install.sh`, or `packaging/test-install.ps1` on Windows. It serves `dist/` locally, installs from there, waits for the game to save a screenshot, lets it update itself, updates it with the installer, and uninstalls. It uses your real user folders and refuses to start if the game is already installed.

To try your own server, put the package and a `SHA256SUMS` file on it and set `LTF_BASE_URL`. The top of `install.sh` and `install.ps1` lists the other settings.

## Icons

`icons/make-icons.sh` redraws them from the penguin in `assets/art/`. Commit the results.

## Names

`app.env` holds the names the scripts share. The installers run on their own, so they repeat them.
