# 10 — GUI: eframe tabs, tray, theme, icons, passphrase gate

Status: ready-for-agent

Dependencies: 01, 02, 03 (can start against traits; tabs wire up as 04–09 land).

## Goal

Build the eframe GUI from ADR 0001 and ADR 0004.

## Work

`src/gui/mod.rs` + `src/gui/tabs/*`:

- `eframe::run_native` app titled "XGuard — DunganSoft Technologies". Tabs: Messages, Senders, Rules, Providers, Settings, Log. Status bar shows run state (Running / Headless / Stopped), last poll, total cost today.
- Tray icon: close window minimizes to tray; menu has Open, Start/Poll, Exit (tray-icon + hidden window pattern; test logic separated from OS calls).
- Theme: dark and light theme switch saved in settings; custom accent color; use bundled icon PNGs.
- Messages tab: recent messages with sender, cleaned text snippet, score 0.00–1.00, class, Photo Trust and photo hash match.
- Senders tab: whitelist add/remove, blocked list with Unblock, review queue with Approve/Reject/Re-test, sender average display.
- Rules tab: learned rules table (text, score, source), enable/delete; Notable Person List editor with CSV Import and Export and "Refresh now" button; refresh cycle dropdown.
- Providers tab: provider list with Add/Edit/Remove/Test; protocol dropdown; key field masked; order arrows; Provider Mode dropdown with N field.
- Settings tab: four Threshold Sliders (Rules, AI, Final, Photo Trust) as 5-position selectors showing cut-off numbers. For Photo Trust, show that Low catches more shared photos and High catches fewer. Also: caps; shared-photo penalty values; log level dropdown, log size MB and keep count; update repository field, "Check for updates" button and banner; image fetch mode; set/change/remove passphrase (passphrase-protected tab re-prompts the passphrase before opening); Export recovery key; Check database / Repair; "Delete all data" with two confirmations and a large red warning that data, key, and logs are deleted forever and cannot be recovered.
- Log tab: scrolling log tail with level colors and a level filter.
- All UI strings simple English. No blocking network on the UI thread: background worker thread + channel for poll loop and refreshes.

## Done when

- `cargo build` runs the GUI on Windows (manual smoke check noted in ticket comments; tests cover state logic without a window).
- Tabs exist and compile; settings changes persist through store.
- Delete-all requires two confirmations.
- No secrets shown in UI except masked fields.

## Files owned

`src/gui/*`, `assets/*` usage, `tests/gui_state.rs`.
