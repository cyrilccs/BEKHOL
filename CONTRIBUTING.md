# Contributing to BEKHOL

Thank you for wanting to help! BEKHOL is a small project: contributions of every size are welcome.

## Ways to help

- **Report a bug**: [open an issue](https://github.com/cyrilccs/BEKHOL/issues) with your system
  (Windows / macOS version), the BEKHOL version (*About*), what you did, what you expected and what happened.
- **Suggest a feature**: open an issue first, so we can agree on the idea before you code it.
- **Translate**: see [Adding a language](#adding-a-language).
- **Suggest texts**: Pesukim, Tehillim themes, gratitude prompts — always with a precise source.
- **Code**: pick an issue or an item of the README roadmap.

## Development setup

See [docs/INSTALLATION.md](docs/INSTALLATION.md). In short:

```sh
npm install
npm run tauri dev
```

Before opening a pull request:

```sh
npm run build                       # TypeScript type check + frontend build
cd src-tauri && cargo test          # engine tests
```

The same checks run automatically on every pull request (Windows and macOS).

## Project principles

Please keep these in mind — they are why BEKHOL exists in this form:

1. **Light and discreet.** No framework, few dependencies, minimal memory. Only the light window
   stays open. Never steal the keyboard focus.
2. **Private.** No server, no account, no telemetry, no automatic network access.
   Data stays in local JSON files.
3. **Respectful.** Religious content must be accurate and sourced. Suggestions are presented as
   such, never as halachic rulings.
4. **Pure, tested logic.** Scheduling, the morning rule and text selection receive time and state
   as parameters and are unit-tested. Add a test with any change there.

## Code layout

| Path | Role |
|---|---|
| `src-tauri/src/engine.rs` | Central engine: a tick every 20 s, guards, one reminder at a time |
| `src-tauri/src/scheduler.rs` | Pure computation of due reminders |
| `src-tauri/src/morning.rs` | Pure morning-message rule |
| `src-tauri/src/content.rs` | Library (built-in + personal texts), localized content, selection |
| `src-tauri/src/monitor.rs` | System state (idle, locked, full screen) — Windows only for now |
| `src-tauri/src/ui.rs` | Windows, tray menu, light menu |
| `src-tauri/src/i18n.rs` | Strings shown by Rust (menus, notifications, errors) |
| `src-tauri/src/commands.rs` | API called by the interface |
| `src/views/` | Main window screens |
| `src/i18n/` | Interface dictionaries |
| `content/` | Built-in texts (compiled into the executable) |

More: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Adding a language

1. Copy `src/i18n/en.ts` to `src/i18n/xx.ts` (`xx` = ISO 639-1 code) and translate every string.
   TypeScript reports any missing key (`npm run build`).
2. Register it in `src/i18n/index.ts` (`DICTS`, `LOCALES`).
3. In `src-tauri/src/i18n.rs`: add a `Lang` variant, map its code in `from_tag`, and translate
   the strings of `t()` and `day_name()`.
4. In `content/*.json`: add an `"xx"` entry next to `"en"`, `"fr"`, `"he"` (a missing one falls back
   to English), and the matching field in the `Loc` struct of `src-tauri/src/content.rs`.
5. Add the language to `bundle.windows.nsis.languages` in `src-tauri/tauri.conf.json`
   (name from the [NSIS language list](https://github.com/nsis-dev/nsis/tree/master/Contrib/Language%20files)).
6. For a right-to-left language, set `dir` in `setLang()` (`src/i18n/index.ts`) and check the screens.

## Pull requests

- One topic per pull request; describe what changes and why, with screenshots for UI changes.
- Keep the existing style (Rust: `cargo fmt`; TypeScript: the style of the surrounding code).
- By contributing, you agree that your contribution is released under the [MIT license](LICENSE).
