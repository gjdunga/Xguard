# GUI with eframe and tray icon in one binary

XGuard is a desktop app built with `eframe` (egui) and `tray-icon`, the same stack as TorTray. There is one `xguard` binary: no arguments opens the GUI; `xguard run --headless` runs the poll loop with a tray icon that can open the GUI or exit; the CLI commands remain. The GUI has tabs (Messages, Senders, Rules, Providers, Settings, Log) and a status bar.

Considered Options: Tauri (needs a web view and a second language; rejected because all code must be Rust).
