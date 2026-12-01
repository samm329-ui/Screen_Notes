# Releasing Screen Notes

This document explains how a build becomes a public download. No prior release
experience is assumed.

## The short version

A release is a **git tag** plus files attached to it on GitHub. Nothing is
uploaded from your PC: GitHub's own Windows machine builds the code, runs the
tests, and attaches the EXE.

```
git tag v0.1.0
git push origin v0.1.0
```

That is the whole release. GitHub Actions does the rest.

## What runs, and when

| Workflow | File | Trigger | What happens |
| --- | --- | --- | --- |
| Build | `.github/workflows/build.yml` | every push to `main`, every PR, manual | tests, builds, uploads a downloadable EXE artifact |
| Release | `.github/workflows/release.yml` | push a `v*` tag, manual | tests, builds, and publishes a GitHub Release with the EXE and a checksum file |

Both run on `windows-latest`, the current Windows Server image from GitHub, with
the `x86_64-pc-windows-msvc` target. That is the same toolchain as the local
`cargo build --release`, so the published EXE behaves like the one you run today.

## Test the pipeline without releasing

1. Open the repository on GitHub and click **Actions**.
2. Select **Release** in the left sidebar.
3. Click **Run workflow** → **Run workflow**.
4. When it finishes, open the run and download the `Screen-Notes-Windows-x64`
   artifact at the bottom of the page.

A manual run stops after the build: the **Publish GitHub Release** job is
skipped unless the run was started by a tag. That makes it a safe rehearsal.

## Cut a real release

1. **Bump the version** in the root `Cargo.toml` (`version = "0.1.0"`), so the
   tag and the crate agree. Commit it.
2. **Tag that commit** and push the tag:

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. **Watch the Actions tab.** The Release workflow runs the test suite first. If
   a test fails, no release is created.
4. **Check the result** at `https://github.com/<owner>/Screen_Notes/releases`.
   The release contains:

   - `Screen-Notes-Windows-x64.exe` - the application
   - `SHA256SUMS.txt` - the checksum you can re-verify

   Release notes are generated from commits since the previous tag. Edit them
   afterwards if you want prose instead.

## What a downloader sees

Windows SmartScreen will warn about an unsigned executable from an unknown
publisher. This is expected: code signing certificates cost money and are not
configured. The user clicks **More info → Run anyway**, or verifies the file:

```powershell
Get-FileHash .\Screen-Notes-Windows-x64.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

The two hashes must match. If they do not, do not run the file.

Signing can be added later for roughly $100-400/year (an Authenticode
certificate, either standard or EV). It removes the warning; it does not change
the code.

## If something goes wrong

- **A test fails:** nothing is published. Fix it, delete the tag, and re-tag:
  `git tag -d v0.1.0`, `git push origin :refs/tags/v0.1.0`, then tag again.
- **The build fails for a Windows-only reason:** the log is in the Actions run
  under the failing step. Reproduce locally with `cargo build --release`.
- **The release is wrong:** edit it on the Releases page, or delete the release
  and the tag and start over. The artifact is replaceable; the tag is just a
  pointer.

## Why Linux and macOS are not published yet

The application controls its windows through Win32 APIs, locating them by title
(`FindWindowW`, `SetWindowPos`). macOS and Linux expose different APIs, and
Wayland forbids apps from positioning their own windows at all, so Linux support
means X11 sessions.

The UI toolkit (GPUI) already supports all three platforms. What is missing is a
native window backend per OS in `crates/screen-notes-platform`. Until that
exists, those platforms would compile into an app that cannot place, move, or
minimize a single note.

When the backends land, the release workflow is already shaped for them: add a
job per platform and list its files in the `publish` step. macOS additionally
needs a `.app` bundle (not a bare binary) and ideally an Apple Developer ID for
notarization; without notarization users must right-click → Open the first time.

## Related

- `.github/workflows/build.yml` and `.github/workflows/release.yml`
- `CONTRIBUTING.md` for the local build and test commands
