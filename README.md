# Zen Journal

A simple, calm desktop journaling app in Rust.

## Features
- **One page per day:** Automatically starts a fresh entry every day.
- **Minimal UI:** Focused writing environment with a low-contrast dark theme.
- **Archive:** View and search all your past entries in one place.
- **Local & Private:** Everything is stored on your machine in Markdown format.

## Setup
1. Install Rust: https://www.rust-lang.org/
2. Clone the repository.
3. Build and run:
   ```bash
   cargo run --release
   ```

## Storage Locations
- **macOS:** `~/Library/Application Support/zen-journal/`
- **Linux:** `$XDG_DATA_HOME/zen-journal/`
- **Windows:** `%APPDATA%\zen-journal`
