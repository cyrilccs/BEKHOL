# Privacy

- No data is sent: no server, no account, no telemetry, no ads.
- No automatic network access. The Internet is only used when you open Tehillim
  or a Sefaria link.
- All data stays on your computer, in `%APPDATA%\org.bekhol.app` (Windows) or
  `~/Library/Application Support/org.bekhol.app` (macOS).
  The Microsoft Store version keeps it in its own private app folder, which Windows deletes
  when you uninstall BEKHOL.
- Presence detection (Windows): BEKHOL only reads **the time since the last keyboard/mouse
  action** (`GetLastInputInfo`), whether the session is locked, and Windows'
  “full screen / presentation” flag. No keystroke, no content and no application name is ever
  read or stored.
- The interface language is read from the operating system settings, locally.
- No access to the microphone, the camera, the screen or your files.
- Restrictive security policy (CSP); only `https://www.sefaria.org/` links and the project's
  GitHub page can be opened.
