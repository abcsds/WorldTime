# wt — World Time · Specification

> **Status:** v0.2 — updated 2026-03-14
> **Binary:** `wt`
> **Repo:** `github:abcsds/worldtime`
> **Distribution:** `nix run github:abcsds/worldtime`

---

## 1. Purpose

`wt` is a terminal UI for comparing the current time across multiple timezones at a glance.
Target users: remote teams, travelers, open-source contributors, anyone who routinely asks
"what time is it there right now?"

### Non-Goals

- Calendar / scheduling app (no events, no invites)
- Network time sync or NTP client
- Persistent data storage beyond a flat config file
- Real-time updates faster than once per minute

---

## 2. Actors

| Actor | Description |
|-------|-------------|
| **User** | Runs `wt` interactively in a terminal |
| **Config file** | `~/.config/worldtime/config.toml` — personal preferences |
| **Nix user** | `nix run github:abcsds/worldtime` with zero local install |

---

## 3. Core Concept: Time Columns

This is the single most important correctness requirement of the entire application.

### 3.1 What the columns mean

The table always has **24 columns**, one per hour (0–23). These columns are anchored to the
**home timezone** (the machine's local timezone, row 0). Column `h` represents the moment in
time when it is `h:00` in the home timezone on `display_date`.

Each **row** for a location shows the **local hour** in that location's timezone at that same
moment in time.

**Concrete example** — Home = CST (UTC−6), Seoul = KST (UTC+9):

```
Column header:   00  01  02  …  14  15  …  23
Home (CST) row:  00  01  02  …  14  15  …  23   ← always 0..23
Seoul (KST) row: 15  16  17  …  05  06  …  14   ← shifted by +15h
```

When home is at midnight (column 0 = 00:00 CST = 06:00 UTC), Seoul is at 15:00 KST.
When home is at 14:00 CST (column 14 = 20:00 UTC), Seoul is at 05:00 KST next day.

### 3.2 Implementation

For each column `h` (0–23):

1. Construct the UTC instant: `home_date + h hours` in the home timezone → UTC.
2. For each location row, convert that UTC instant to the location's local time.
3. The cell displays that local hour and uses its local day-period for background coloring.
4. The cell's date (for weekend detection) is the local date in that row's timezone at that instant.

**DST safety:** When converting home `h:00` on `display_date` to UTC, use `.earliest()` for
ambiguous hours (fall-back) and `.latest()` for non-existent hours (spring-forward gap) rather
than `.single().expect()` (which panics).

### 3.3 Current-hour highlight

The **current moment** is `Local::now()` in the home timezone. The column whose header matches
`Local::now().hour()` in the home timezone is highlighted (inverted/bold) across all rows — but
only when `display_date == today`.

---

## 4. Rows

### 4.1 Home row (row 0)

- Always the **machine's local timezone**, auto-detected via `chrono::Local`.
- Shown first, marked with 🏠.
- May optionally have a display name from config (see §6). If no name is configured, display
  the IANA timezone name (e.g., "America/Chicago").
- The home row's columns are always 00–23 (by definition, since columns are anchored to it).

### 4.2 Location rows (rows 1..n)

- One row per configured location, in config order.
- Each cell shows the local hour in that timezone at the moment column `h` represents (§3.2).
- Background color reflects the **local** day period at that cell (not the home timezone's period).
- "Now" column shows `HH:MM ABBR` for the current time in that timezone.

---

## 5. Color Zones

Each cell's background is determined by the **local hour** displayed in that cell:

| Local hour range | Period | Catppuccin Mocha color | Semantic |
|-----------------|--------|------------------------|----------|
| 20–23, 0–4 | **Night** | base00 `#1e1e2e` (near-black navy) | Sleep |
| 5–6 | **Dawn** | base09 `#fab387` (orange) | Early morning |
| 7–17 | **Day** | base0A `#f9e2af` (yellow) | Working hours |
| 18–19 | **Dusk** | base08 `#f38ba8` (red-orange) | Evening |

Weekend cells (Sat/Sun local date): foreground text in `base0B` (green) to distinguish from
weekday cells regardless of day period.

### 5.1 Current-hour cell highlight

When `display_date == today`, the column matching `Local::now().hour()` gets `REVERSED` modifier
on top of its period background, making it visually pop across all rows.

---

## 6. Configuration

### 6.1 File location

```
~/.config/worldtime/config.toml
```

### 6.2 Format

```toml
# Optional: display name for the home (local) timezone row.
# If omitted, the IANA timezone name is used.
home_name = "Home"

[[locations]]
name = "Seoul"
timezone = "Asia/Seoul"

[[locations]]
name = "Mexico City"
timezone = "America/Mexico_City"

[[locations]]
name = "Vienna"
timezone = "Europe/Vienna"
```

Each `[[locations]]` entry has:
- `name` (string, required): Display label in the Location column.
- `timezone` (string, required): IANA timezone identifier (e.g., `"Asia/Seoul"`).

### 6.3 Priority / merge rules

Locations are resolved in this order, with later steps overriding earlier ones:

1. **Built-in defaults** (used when no config file exists):
   - Seoul (`Asia/Seoul`)
   - Mexico City (`America/Mexico_City`)
   - Vienna (`Europe/Vienna`)

2. **User config file** (`~/.config/worldtime/config.toml`): If the file exists and has one or
   more `[[locations]]` entries, its list **replaces** the built-in defaults entirely. Empty
   config → defaults remain.

3. **CLI `--add` flag** (see §7): One or more timezones appended to the resolved list after step 2.

4. **CLI `--locations` flag** (see §7): Replaces the non-home list entirely (overrides config
   and defaults).

### 6.4 Auto-scaffold

On first run, if `~/.config/worldtime/config.toml` does not exist, `wt` creates it with the
built-in defaults (Seoul, Mexico City, Vienna) and prints a notice to stderr.

---

## 7. CLI Interface

```
wt [OPTIONS]

OPTIONS:
  -h, --help                    Print this help and exit
  -V, --version                 Print version and exit
  --add <TZ>[,<TZ>...]          Append one or more IANA timezones to the location list
                                e.g.: wt --add Europe/London,Asia/Tokyo
  --locations <TZ>[,<TZ>...]    Replace the non-home location list entirely
                                e.g.: wt --locations UTC,America/New_York

KEYS (interactive):
  ←  /  →      Previous / next day
  t             Jump back to today
  q  / Ctrl+C  Quit
  ?  / h        Help overlay (shows key bindings)
```

### 7.1 `--add` behavior

Parses each comma-separated value as an IANA timezone. Appends a `Location` with `name` set to
the IANA string and `timezone` set to the same string. If an IANA string is unrecognised,
print an error to stderr and exit 1.

### 7.2 `--locations` behavior

Replaces the non-home location list entirely (equivalent to: ignore config `[[locations]]` and
built-in defaults, use only the provided list). Same parsing/validation rules as `--add`.

### 7.3 Timezone name resolution in CLI

Timezones passed via `--add` / `--locations` are raw IANA identifiers only (e.g.,
`America/New_York`). No city-name lookup is performed — the IANA name is used as the display
label as well.

---

## 8. Weekend Detection & Conflict Indicator

### 8.1 Weekend definition

Saturday or Sunday in the **local** date for that cell's timezone at that moment in time.

### 8.2 Conflict indicator

For each column `h`, if any row is on a weekend date while another row is on a weekday date
(at the same UTC instant), show `⚠` in the conflicting cells of that column instead of the
local hour number.

**Anchor:** The UTC instant for column `h` is derived from the **home timezone** local time
`h:00` on `display_date` → UTC (same anchor used for time-shifting in §3.2). This ensures the
conflict indicator aligns with the displayed column.

### 8.3 Conflict coloring

Conflict cells retain their day-period background but display `⚠` as the label, giving visual
continuity while signaling the mismatch.

---

## 9. Calendar Footer

Displayed at the bottom of the screen (height 3, bordered):

```
◀  Mon 09    Tue 10    Wed 11   [Thu 12 ★]   Fri 13  ▶    q:quit  t:today  ?:help
```

- Shows 5 consecutive dates: `display_date − 2` through `display_date + 2`.
- The currently viewed date (`display_date`) is highlighted (REVERSED + BOLD).
- Today's date is marked with `★`.
- `◀` / `▶` are visual affordances for ← / → keys.
- Hint text `q:quit  t:today  ?:help` shown on the right.

---

## 10. UI Layout

```
┌── title bar (height 1) ────────────────────────────────────────────────────────┐
│ wt — World Time          2026-03-14 Saturday                                   │
├── timezone table (Min height 3, fills remaining space) ────────────────────────┤
│  Location           │ Now        │ 00 01 02 03 04 05 06 07 08 09 10 … 23       │
│  ─────────────────────────────────────────────────────────────────────────      │
│  Local (CST) 🏠     │ 14:32 CST  │ ░░ ░░ ░░ ░░ ░░ 🌅 ☀  ☀  ☀  ☀ [☀] … ░░    │
│  Seoul              │ 05:32 KST  │ ☀  ☀  ☀  ░░ ░░ ░░ ░░ ░░ ░░ ░░ ░░ … ☀     │
│  Mexico City        │ 14:32 CST  │ ░░ ░░ ░░ ░░ ░░ 🌅 ☀  ☀  ☀  ☀ [☀] … ░░    │
│  Vienna             │ 21:32 CET  │ ░░ ░░ ░░ ░░ ░░ ░░ 🌅 ☀  ☀  ☀  ☀  … ░░    │
├── calendar footer (height 3) ──────────────────────────────────────────────────┤
│  ◀  Wed 11   Thu 12  [Sat 14 ★]  Sun 15   Mon 16  ▶   q:quit  t:today  ?:help │
└────────────────────────────────────────────────────────────────────────────────┘
```

Column widths:
- Location: 20 chars
- Now: 10 chars
- Each hour cell: 3 chars (left-padded two-digit number or `⚠ `)

---

## 11. Theme / base16 Integration

Default palette: **Catppuccin Mocha** (16 base16 colors).

Override via environment variables `BASE16_COLOR_00` through `BASE16_COLOR_0F`, each a 6-char
hex string (with or without `#`). Missing or malformed entries fall back to the default per slot.

Semantic palette usage:

| base16 slot | Semantic use |
|-------------|-------------|
| base00 | Night cell background; column separator text |
| base05 | Default foreground text |
| base08 | Dusk cell background |
| base09 | Dawn cell background |
| base0A | Day cell background |
| base0B | Weekend foreground (green) |
| base0D | Current-hour header highlight background |

Integration with [nix-colors](https://github.com/Misterio77/nix-colors) home-manager:

```nix
home.sessionVariables = lib.mapAttrs'
  (name: value: lib.nameValuePair "BASE16_COLOR_${name}" value)
  config.colorScheme.palette;
```

---

## 12. Distribution

### 12.1 Nix flake

Any user can run without any local install:

```sh
nix run github:abcsds/worldtime
```

Or with arguments:

```sh
nix run github:abcsds/worldtime -- --add Europe/London
```

The flake exposes `packages.default` built via `rustPlatform.buildRustPackage` with
`cargoLock.lockFile = ./Cargo.lock`. Both `Cargo.lock` and `flake.lock` are committed.

### 12.2 Cargo

```sh
cargo install --git https://github.com/abcsds/worldtime
```

---

## 13. Known Bugs & Deferred Work (v0.1 → v0.2)

These are open issues carried from the initial implementation review:

| # | Severity | Description | Fix |
|---|----------|-------------|-----|
| B1 | **Blocker** | `hour_cells()` shows the same hours 0–23 in every row — time is not shifted per timezone | Rewrite `hour_cells` to anchor on home TZ and convert to each row's local time (§3.2) |
| B2 | **Blocker** | `weekend_conflicts()` uses UTC as anchor, misaligned with column display | Rewrite to use home-TZ local time as anchor, matching §3.2 |
| B3 | **Blocker** | `.single().expect()` in `hour_cells` panics on DST transition dates | Use `.earliest()`/`.latest()` fallback (§3.2) |
| B4 | Minor | `.cargo/config.toml` (local Nix linker path) not gitignored | Add `.cargo/` to `.gitignore` |
| B5 | Minor | `home_timezone` config field parsed but never used | Wire to auto-detection fallback or remove |
| B6 | Minor | Help overlay (`?`/`h`) is a no-op stub | Implement in-TUI help overlay |
| B7 | Minor | Default locations are Kansas City + León, Mx | Change to Seoul, Mexico City, Vienna (§6.1) |
| B8 | Minor | Config always creates default file (prevents clean slate) | See §6.3 merge rules |
| B9 | Minor | No `--add` / `--locations` CLI flags | Implement per §7 |

---

## 14. Future Features (Backlog)

| Feature | Notes |
|---------|-------|
| `--live` mode | Auto-refresh every 60s, blinking cursor at current hour |
| `--json` output | Machine-readable table for piping to `jq` |
| `--12h` / `--24h` | 12-hour AM/PM display toggle (default 24h) |
| `/` fuzzy search | In-TUI: press `/` to add a temporary row by IANA zone name |
| DST warning | Flag upcoming DST transitions within 7 days |
| ICS holiday import | Read `.ics` files, mark holidays on calendar footer |
| Mouse support | Click calendar dates to navigate |
| tmux status-bar | `--tmux`: compact single-line output for tmux status bar |
| Nerd Font icons | Moon/sun/cloud per period; graceful ASCII fallback |
| Config hot-reload | Watch config file with inotify, re-render on change |
| Starship module | Document integration with Starship prompt |
