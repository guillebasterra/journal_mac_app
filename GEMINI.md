# Zen Journal — Desktop App Spec

---

# 1. Purpose

Build a simple, calm desktop journaling app in Rust.

Core idea:
- One blank page per day.
- No file management.
- No visible giant journal while writing.
- Clean, low-contrast design.
- Local and private.

Open → Write → Close.  
The archive grows quietly in the background.

---

# 2. Core Behavior

## 2.1 Writing Mode (Default)

When the app opens:

- Show today's date as a large heading.
- Show a large blank text area underneath.
- Do NOT show past entries.
- Only one entry per day.
- The entry title is the date.

Example:

    Tuesday 20 January 2026

    [blank space to write]

The date is auto-generated using the user's local time.

---

## 2.2 Archive Mode

User can switch to “View Journal”.

Archive mode:
- Shows full journal (`journal.md`)
- Scrollable
- Simple search
- Read-only by default

Button to return to Writing mode.

---

# 3. Storage Model

The app manages everything internally.

Files:

    today.md      (current draft)
    journal.md    (full aggregated journal)
    config.toml   (settings)

The user never manages multiple daily files.

---

# 4. Aggregation Logic

Aggregation happens on app launch.

If:
- `today.md` was created on a previous date

Then:
- Append it to `journal.md`
- Add a separator (`---`) if enabled
- Clear `today.md`
- Create fresh blank entry for today

Optional:
- “Sync Now” button in UI to force aggregation.

No background service required.

---

# 5. Journal Format

Example `journal.md`:

    # Tuesday 20 January 2026

    Today I felt calm.

    ---

    # Wednesday 21 January 2026

    Another entry.

Rules:
- Each entry starts with `# DATE`
- Chronological order
- Append-only by default

---

# 6. Date Format Options

User can choose:

1. Tuesday 20 January 2026 (default)
2. 2026-01-20 (Tue)
3. Jan 20, 2026

Configured in Settings (`config.toml`).

---

# 7. UI Requirements

Single window app.

Writing mode layout:
- Date heading at top
- Large text editor
- Minimal top bar:
  - Save
  - Sync
  - View Journal
  - Settings

Archive mode layout:
- Scrollable text view
- Search field
- Back button

Design:
- Low contrast
- Soft dark background
- Comfortable margins
- Clean typography
- No clutter

---

# 8. Storage Location

Use OS data directories.

Linux:
    $XDG_DATA_HOME/zen-journal/

macOS:
    ~/Library/Application Support/zen-journal/

Windows:
    %APPDATA%\zen-journal\

Files created:

    journal.md
    today.md
    config.toml

Files should be user-only when possible.

---

# 9. Technical Stack

Language:
    Rust (stable)

Recommended desktop framework:
    eframe / egui

Reason:
- Pure Rust
- No Node required
- Cross-platform
- Simple for MVP

---

# 10. Dependencies

Example `Cargo.toml`:

    [dependencies]
    eframe = "0.24"
    chrono = "0.4"
    directories = "5"
    serde = { version = "1.0", features = ["derive"] }
    toml = "0.7"

User must install:
    Rust + Cargo

Build:

    cargo build --release
    cargo run --release

Cargo automatically installs dependencies.

---

# 11. Nonfunctional Requirements

- Fast startup
- Small binary
- Offline-only
- Local storage only
- Human-readable markdown
- Minimal UI
- Calm aesthetic
- Cross-platform (macOS, Windows, Linux)

---

# 12. Edge Cases

- If user skips multiple days:
  - Only append non-empty entries (MVP)
- If app crashes:
  - Auto-save protects `today.md`
- Past entries:
  - Read-only by default
  - Editing optional via config

---

# 13. MVP Checklist

- Single writing window
- Auto-generated date heading
- Auto-save draft
- On-launch aggregation
- Archive view
- Simple search
- Settings panel

---

# 14. Summary

Zen Journal is a minimal Rust desktop app that:

- Opens to one blank page per day.
- Prefills the date.
- Saves locally.
- Automatically aggregates entries.
- Keeps the interface quiet and intentional.

One day.  
One page.  
No friction.
