# Architecture

Goal: stay very light. Tauri 2 (Rust + the system web view), TypeScript without a framework,
JSON files. No server, no database.

```
src-tauri/src/
  main.rs       startup, plugins, window events
  engine.rs     central engine: 20 s tick, guards (§28), one reminder at a time
  scheduler.rs  pure computation of due reminders (aligned interval, fixed times, days, range)
  morning.rs    pure morning-message rule (§9)
  content.rs    library (built-in + personal), localized content, selection without repetition
  i18n.rs       interface language (auto = OS language) and the strings shown by Rust
  monitor.rs    Windows: idle time (GetLastInputInfo), lock (WTS),
                full screen / presentation (SHQueryUserNotificationState)
  ui.rs         light, reminder window, main window, menus, tray icon
  store.rs      atomic JSON read / write
  commands.rs   API called by the interface
src/            light.ts, reminder.ts, main.ts + views/*
src/i18n/       interface dictionaries (en.ts is the reference type)
content/        built-in texts in en / fr / he (compiled into the executable)
```

## Principles

- **Pure, tested logic**: `scheduler`, `morning`, `content`, `i18n` and the guards receive time and
  state as parameters (`cargo test`, including cases A–F of §9.4).
- **No catch-up**: on each tick, only reminders in the last window `(last check, now]`,
  capped at 2 min, are considered. After sleep or shutdown, past reminders are simply skipped.
  Clock going back (end of daylight saving time): nothing is replayed.
- **Morning message**: one rule evaluated on each tick — new date, minimum time reached,
  session unlocked, keyboard/mouse input less than a minute ago, not shown yet. It covers startup,
  unlock, wake-up, a PC left on overnight and the first activity of the day.
- **Languages**: the `language` setting is `auto`, `en`, `fr` or `he`. Rust resolves it
  (`i18n::resolve`, `auto` → OS language via `sys-locale`, English if unsupported) and gives the
  result to the interface (`app_info.lang`). Built-in texts are stored with one entry per language
  (`Loc`); a Pasuk keeps its Hebrew source in every language. Moments of the day the user has not
  edited follow a language change.
- **Memory**: only the light stays open; other windows are destroyed when closed. On Windows,
  WebView2 runs in software rendering (`--disable-gpu`): no heavy GPU process.
- **No focus stealing**: the light and reminders are created `focusable(false)` (`WS_EX_NOACTIVATE`).

## Known limits

- Windows “Do not disturb”: no public API, not detected.
- Automatic Shabbat / Yom Tov suspension: not implemented (manual pause).
- Import / export: not implemented.
- macOS: `monitor.rs` returns neutral values (user present, session unlocked, not full screen).
- Linux: compiles, not tested.
