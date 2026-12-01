# Releasing Screen Notes

This document explains how a build becomes a public download. No prior release
experience is assumed.

## The short version

A release is a **git tag** plus files attached to it on GitHub. Nothing is
uploaded from your PC: GitHub's own machines build the code for all three
platforms, run the tests, and attach the files.

```
git tag v0.2.0
git push origin v0.2.0
```

That is the whole release. GitHub Actions does the rest.

## What runs, and when

| Workflow | File | Trigger | What happens |
| --- | --- | --- | --- |
| Build | `.github/workflows/build.yml` | every push to `main`, every PR, manual | tests, builds and packages Windows, Linux and macOS artifacts |
| Release | `.github/workflows/release.yml` | push a `v*` tag, manual | the same three builds, then publishes one GitHub Release with every file and a combined checksum file |

| Job | Runner | Output |
| --- | --- | --- |
| Windows x64 | `windows-latest`, `x86_64-pc-windows-msvc` | `Screen-Notes-Windows-x64.exe` |
| Linux x64 (X11) | `ubuntu-22.04`, `x86_64-unknown-linux-gnu` | `Screen-Notes-Linux-x64.tar.gz` (binary, icon, desktop entry, README) |
| macOS universal | `macos-latest`, `aarch64-apple-darwin` + `x86_64-apple-darwin` | `Screen-Notes-macOS-universal.zip` (`.app` bundle, both architectures) |

All jobs run `cargo test --workspace --locked` before building, and the build is
`--locked`, so a successful run proves the tagged commit builds from the
committed `Cargo.lock` with nothing newer pulled in.

The macOS job builds both architectures and joins them with `lipo`, then writes
`Contents/Info.plist` and an `.icns` icon from `assets/logo.png`. The Windows
job embeds the same icon and the crate version into the EXE through `build.rs`.

## Test the pipeline without releasing

1. Open the repository on GitHub and click **Actions**.
2. Select **Release** in the left sidebar.
3. Click **Run workflow** → **Run workflow**.
4. When it finishes, download the three artifacts from the run.

A manual run stops after the builds: the **Publish GitHub Release** job is
skipped unless the run was started by a tag. That makes it a safe rehearsal.

## Cut a real release

1. **Bump the version** in the root `Cargo.toml` (`version = "0.2.0"`), so the
   tag, the Windows file version and the macOS bundle version agree. Commit it.
2. **Tag that commit** and push the tag:

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

3. **Watch the Actions tab.** If any platform fails to test or build, no
   release is created.
4. **Check the result** at `https://github.com/<owner>/Screen_Notes/releases`.
   The release contains:

   - `Screen-Notes-Windows-x64.exe`
   - `Screen-Notes-Linux-x64.tar.gz`
   - `Screen-Notes-macOS-universal.zip`
   - `SHA256SUMS.txt` - all three hashes in one file

   Release notes are generated from commits since the previous tag. Edit them
   afterwards if you want prose instead.

## What a downloader sees

### Windows

SmartScreen warns about an unsigned executable from an unknown publisher. The
user clicks **More info → Run anyway**, or verifies the file:

```powershell
Get-FileHash .\Screen-Notes-Windows-x64.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Signing can be added later for roughly $100-400/year (an Authenticode
certificate, either standard or EV). It removes the warning; it does not change
the code.

### Linux

```bash
tar -xzf Screen-Notes-Linux-x64.tar.gz
./Screen-Notes-Linux-x64/screen-notes
```

Window positioning requires an **X11** session. Wayland deliberately forbids
applications from placing their own windows, so under pure Wayland the app runs
but moves, resizes and always-on-top requests are refused. XWayland sessions
work. Runtime libraries for Debian/Ubuntu are listed in the archive's
`README.txt`.

### macOS

```bash
unzip Screen-Notes-macOS-universal.zip
xattr -dr com.apple.quarantine "Screen Notes.app"
open "Screen Notes.app"
```

The bundle is universal (Apple silicon and Intel) but **unsigned and not
notarized**. Gatekeeper therefore blocks the first launch; the right-click →
**Open** → **Open** route also works. Removing the warning for good needs an
Apple Developer Program membership (about $99/year) plus `codesign` and
`notarytool` steps in the macOS job. Without that account, document the
workaround instead of shipping a broken signature.

## Platform notes

- **Linux is X11 only by design.** Extending the backend to Wayland would mean
  asking the compositor for permission instead of placing windows, which is a
  different product behaviour, not a flag.
- **macOS cards draw their own window controls.** The native title bar and
  traffic lights are hidden so each note looks the same as on Windows; window
  moves use AppKit's own drag loop.
- **The X11 clipboard is left to GPUI.** Reading it from native code would block
  the render loop on an asynchronous protocol with another client.
- **The Linux/macOS builds use the same GPUI version as Windows.** They are
  compiled and unit-tested on every run, but the Windows build has had the most
  hands-on desktop use.

## If something goes wrong

- **A test fails:** nothing is published. Fix it, delete the tag, and re-tag:
  `git tag -d v0.2.0`, `git push origin :refs/tags/v0.2.0`, then tag again.
- **One platform fails to build:** the other jobs still upload their artifacts,
  but the publish job does not run. Read the failing step in the Actions log,
  reproduce locally if you have that OS, or fix forward on `main` using the
  Build workflow as the signal.
- **A packaging step fails but the build succeeded:** the usual culprits are the
  Linux runtime package list changing, `sips`/`iconutil` icon sizes, or a
  missing asset. The Build workflow on `main` runs the same packaging, so
  iterate there before tagging again.
- **The release is wrong:** edit it on the Releases page, or delete the release
  and the tag and start over. The artifact is replaceable; the tag is just a
  pointer.

## Related

- `.github/workflows/build.yml` and `.github/workflows/release.yml`
- `CONTRIBUTING.md` for the local build and test commands
