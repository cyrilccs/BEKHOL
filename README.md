<p align="center">
  <img src="assets/logo.svg" alt="BEKHOL logo" width="96" height="96" />
</p>

<h1 align="center">BEKHOL — בכל</h1>

<p align="center">
  <i>בְּכָל־דְּרָכֶיךָ דָעֵהוּ — “In all your ways, know Him.” (Proverbs 3:6)</i>
</p>

<p align="center">
  A small, quiet desktop app to remember Hashem during the day.<br/>
  Free · open source · offline · no account · no ads · no tracking<br/>
  English · Français · עברית
</p>

<p align="center">
  <a href="https://github.com/cyrilccs/BEKHOL/releases/latest"><b>⬇ Download for Windows / macOS</b></a>
</p>

---

## What is BEKHOL?

Our days are full of ordinary activities: working, eating, travelling, looking after our family.
The Torah teaches that all of them can become a way to come closer to Hashem.

BEKHOL sits discreetly on your desktop and, a few times a day, invites you to stop for
a few seconds: to remember Hashem, to thank Him, and to renew the *Kavanah* (intention)
behind what you are doing. It is not a new obligation, just a gentle invitation to turn
the everyday (*Chol*) into something holy (*Kodesh*).

It was designed to stay out of the way: it never steals the keyboard, stays silent
during presentations and full-screen apps, and uses very little memory.

## Screenshots

<p align="center">
  <img src="docs/screenshots/pasuk.png" alt="A Pasuk in Hebrew with its English translation" width="49%" />
  <img src="docs/screenshots/tehillim.png" alt="Choosing a chapter of Tehillim by number or theme" width="49%" />
</p>
<p align="center">
  <img src="docs/screenshots/settings.png" alt="Settings: language, startup and reminder style" width="49%" />
  <img src="docs/screenshots/about.png" alt="About BEKHOL" width="49%" />
</p>
<p align="center">
  <img src="docs/screenshots/menu.png" alt="The floating light and its menu" width="260" />
</p>

## Features

### The floating light
- A small golden light floats on your desktop. Click it to open the menu, drag it anywhere
  (its position is remembered, including on a second screen).
- During a reminder it glows softly. Color, size, opacity and “always on top” are adjustable,
  and it can be hidden entirely.

### Reminders
- **Choose how you are reminded**: the light glows, a small window shows a short text,
  a system notification, and/or a soft chime. Uncheck everything for a silent mode
  (manual reading only).
- **Choose when**: every 15 min to 3 h (or a custom interval), within a time range,
  on the days you pick (e.g. hourly from 8:00 to 19:00: 9:00, 10:00…).
- **Moments of the day**: fixed-time reminders with their own text — e.g. *during work*,
  *before lunch*, *early afternoon*, *end of the day*. Four are suggested; add your own.
- **Morning message**: once a day, the first time you actually sit at the computer
  (after startup, unlock or wake-up), a short Kavanah for the day. The text can be customized.
- **No missed-reminder avalanche**: after sleep or shutdown, past reminders are simply skipped.

### Texts and reading
- **Pesukim** (verses) in Hebrew with Nikud, with an English or French translation and
  a link to the source on [Sefaria](https://www.sefaria.org).
- **Gratitude** prompts (*Hakarat HaTov*) and **Kavanah** suggestions
  (“Why am I doing what I am doing?”), which you can rewrite.
- **Tehillim**: read any of the 150 chapters — by number, at random, a short one, by theme,
  your favorites, or continue where you left off. Hebrew without Te'amim, side by side with
  a public-domain translation (JPS 1917 in English, Rabbinat 1899 in French), loaded from Sefaria.
- **Your own texts**: add personal texts (Hebrew, English, French), tag them by category,
  or duplicate a built-in text to make your own version. Updates never touch them.
- **Favorites**, categories (*Emunah*, *Bitachon*, *Parnasah*, *Chesed*…), and selection
  modes: random, in order, favorites only, your texts only, chosen categories.
  The same text is never shown twice in a row.

### Respectful of your focus
- No reminder while the session is locked, when you are away (configurable idle time),
  during a full-screen presentation, video or game, or while you are reading in BEKHOL.
- One reminder at a time; they close by themselves (hovering pauses the countdown).
- Pause from the menu: 15 min, 30 min, 1 h, 2 h, until tomorrow, or indefinitely.

### Languages
The interface is available in **English, French and Hebrew** (right-to-left layout).
By default BEKHOL follows the operating system language: French and Hebrew systems get their
language, every other system gets English. You can change it any time in *Settings → General*.
The Windows installer also speaks these three languages.

### Hebrew display
Three embedded Hebrew fonts (Frank Ruhl Libre, David Libre, Noto Serif Hebrew) or the system font,
adjustable size, and the Divine Name shown abbreviated (ה׳) or as written.

### Privacy
Everything stays on your computer. No server, no account, no telemetry, no ads.
The only network access is when *you* open Tehillim or a Sefaria link.
Presence detection only reads the *time since the last keyboard/mouse input* — never what you type.
Details: [docs/PRIVACY.md](docs/PRIVACY.md).

## Installation

Download the latest version from the [Releases page](https://github.com/cyrilccs/BEKHOL/releases/latest).

### Windows 10 / 11
1. Download `BEKHOL_x.y.z_x64-setup.exe` and run it. It installs for the current user,
   without administrator rights.
2. The installer is not code-signed yet, so Windows SmartScreen may say
   “Windows protected your PC”: click **More info → Run anyway**.

BEKHOL then lives in the notification area, near the clock.
To uninstall: *Settings → Apps → BEKHOL → Uninstall*.

### macOS 11+ (Apple Silicon and Intel)
1. Download the `.dmg`, open it, and drag **BEKHOL** into **Applications**.
   - **Apple Silicon (M1 and later)**: take `BEKHOL_x.y.z_aarch64.dmg`, signed with an Apple
     Developer ID.
   - **Intel**: take `BEKHOL_x.y.z_universal.dmg` (ad-hoc signed only).
2. If macOS refuses to open it the first time (unsigned universal build):
   go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway**.
   (On macOS 14 and earlier you can also right-click the app → **Open**.)

BEKHOL then lives in the menu bar. To uninstall, move it from Applications to the Trash.

> macOS support is new: reminders, the light, Tehillim and settings work, but idle and
> full-screen detection are Windows-only for now (see [Roadmap](#roadmap)).

## Build from source

Requirements: [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (stable) and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system
(Windows: Visual Studio Build Tools with C++ and WebView2; macOS: Xcode Command Line Tools).

```sh
git clone https://github.com/cyrilccs/BEKHOL.git
cd BEKHOL
npm install
npm run tauri dev       # run in development mode
npm run tauri build     # build the installer for your system
cd src-tauri && cargo test   # engine tests (scheduling, morning rule, selection, languages…)
```

The installer is written to `src-tauri/target/release/bundle/` (`nsis/` on Windows,
`dmg/` and `macos/` on macOS). More details: [docs/INSTALLATION.md](docs/INSTALLATION.md).

## How it works

BEKHOL is built with [Tauri 2](https://v2.tauri.app): a small Rust core and the system web view,
with a TypeScript interface and no framework. No database, just a few JSON files.
The installer weighs about 1.5 MB.

```
src-tauri/src/   Rust core: reminder engine, scheduler, morning rule, content, windows & menus, languages
src/             TypeScript interface: light, reminder window, main window (views/), dictionaries (i18n/)
content/         built-in texts (Pesukim, gratitude, moments, Kavanah), in English, French and Hebrew
```

The scheduling logic is pure and unit-tested. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Contributing

Contributions are very welcome — bug reports, ideas, translations, texts and code.

- **Found a bug or have an idea?** [Open an issue](https://github.com/cyrilccs/BEKHOL/issues).
- **Want to code?** Read [CONTRIBUTING.md](CONTRIBUTING.md), then open a pull request.
  Every pull request is checked automatically (types, build, engine tests on Windows and macOS).

### Roadmap
Good places to start:
- **Shabbat and Yom Tov**: automatic suspension based on the Jewish calendar and location.
- **macOS**: idle, locked-session and full-screen detection (`src-tauri/src/monitor.rs`).
- **Linux** support.
- **More languages**: add a dictionary in `src/i18n/` and a few strings in `src-tauri/src/i18n.rs`.
- **More texts**: Pesukim, Tehillim themes, moments of the day (with their sources).
- Import / export of personal texts and settings.
- Code signing of the Windows and macOS installers.

## Credits and licenses

- Code: [MIT license](LICENSE) © David Cohen Solal.
- Hebrew text of the Pesukim and Tehillim: *Miqra according to the Masorah* (CC-BY-SA 4.0),
  via [Sefaria](https://www.sefaria.org). Tehillim translations: JPS 1917 (English) and
  Bible du Rabbinat 1899 (French), public domain. Other texts were written for BEKHOL.
  Details: [content/LICENSES.md](content/LICENSES.md).
- Fonts: Frank Ruhl Libre, David Libre, Noto Serif Hebrew (SIL Open Font License 1.1).

The texts suggested for the moments of the day are personal wordings, not obligatory prayers.
BEKHOL's pause feature is in no way a permission to use a computer on Shabbat or Yom Tov.

---

<p align="center">
  Le'ilui Nishmat Claude Meyer ben Esther<br/>
  <span dir="rtl">לעילוי נשמת קלוד מאיר בן אסתר ז״ל</span>
</p>
