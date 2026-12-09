# Installation and build

## Install (users)

### Windows 10 / 11

Run `BEKHOL_<version>_x64-setup.exe`. It installs for the current user, without administrator
rights. WebView2 is already present on Windows 10/11; otherwise the installer downloads it.
The installer is shown in English, French or Hebrew, following the Windows language.

The installer is not signed: Windows SmartScreen may show “Windows protected your PC” →
**More info** → **Run anyway**.

Uninstall: Windows Settings → Apps → BEKHOL. Data (`%APPDATA%\org.bekhol.app`) is kept;
delete it by hand if needed.

### macOS 11+

Open the `.dmg` and drag BEKHOL into Applications. On Apple Silicon, prefer
`BEKHOL_x.y.z_aarch64.dmg`, signed with an Apple Developer ID. The `universal` build (Intel)
is ad-hoc signed only and not notarized: on first launch, open **System Settings → Privacy & Security** and click **Open Anyway**.

If macOS says the app “is damaged”, remove the download quarantine once:

```sh
xattr -cr /Applications/BEKHOL.app
```

Data: `~/Library/Application Support/org.bekhol.app/`.

## Build (developers)

Requirements: Node.js ≥ 20, Rust stable, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/):

- **Windows**: Visual Studio Build Tools (C++ workload, MSVC).
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).

```sh
npm install
npm run tauri dev      # development
npm run tauri build    # installer for the current system
cd src-tauri && cargo test   # engine tests (scheduling, morning rule, selection, languages…)
```

Output:

| System | Command | Result |
|---|---|---|
| Windows | `npm run tauri build` | `src-tauri/target/release/bundle/nsis/BEKHOL_<version>_x64-setup.exe` |
| macOS (this Mac's chip) | `npm run tauri build -- --bundles app,dmg` | `src-tauri/target/release/bundle/dmg/` |
| macOS (universal) | `rustup target add aarch64-apple-darwin x86_64-apple-darwin` then `npm run tauri build -- --target universal-apple-darwin --bundles app,dmg` | `src-tauri/target/universal-apple-darwin/release/bundle/dmg/` |

A macOS build needs a Mac: Apple's toolchain does not run on Windows. Without a Mac, use the
GitHub Actions workflow below.

## Publish a release

`.github/workflows/release.yml` builds the Windows installer and a universal macOS `.dmg`
on GitHub's machines, and attaches them to a **draft** release:

1. Update `version` in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`.
2. Commit, then tag and push: `git tag v0.2.0 && git push origin v0.2.0`
   (or run the workflow by hand from the *Actions* tab).
3. When the workflow is done, review the draft on the *Releases* page and publish it.

## Microsoft Store package (MSIX)

Microsoft signs Store packages itself, so there is no certificate to buy and no SmartScreen warning.
It needs the Windows SDK (`makeappx.exe`). The Store identity is already set in the script; a fork
must pass its own (`-IdentityName`, `-Publisher`, `-PublisherDisplayName`).

```powershell
powershell -ExecutionPolicy Bypass -File src-tauri/msix/build.ps1
```

Upload the result, `src-tauri/target/release/bundle/msix/BEKHOL_<version>_x64.msix`, to Partner Center.
The package version is the app version with its first number raised by one (0.1.1 → 1.1.1.0),
because the Store refuses versions starting with 0.

## Local data

| File | Content |
|---|---|
| `settings.json` | Settings |
| `state.json` | Date of the last morning message, light position, pause, favorites |
| `user_texts.json` | Personal texts (never modified by an update) |

Folder: `%APPDATA%\org.bekhol.app\` (Windows), `~/Library/Application Support/org.bekhol.app/` (macOS).
An unreadable file is renamed `*.json.corrompu`, never deleted.
