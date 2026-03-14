# wt — World Time · Specification

> **Version:** 0.5 · **Updated:** 2026-03-14
> **Binary:** `wt` · **Repo:** `github:abcsds/worldtime`
> **Run anywhere:** `nix run github:abcsds/worldtime --`

---

## How to Read This Document

This is the authoritative contract between the user and the implementation.
Each requirement carries a status badge. The implementation is considered correct only when the
user has approved every requirement (`✅`).

### Status Legend

| Badge | Tag | Meaning |
|-------|-----|---------|
| `⬜` | **TODO** | Not yet implemented |
| `🔄` | **WIP** | Work started, not complete |
| `👁` | **REVIEW** | Implemented — awaiting user review |
| `↩` | **REFINE** | User reviewed, changes requested |
| `❌` | **FAILED** | Implementation exists but is wrong |
| `🐛` | **BROKEN** | Partially working with a known defect |
| `✅` | **APPROVED** | User-reviewed and accepted |

**Workflow:** Implementation → `👁 REVIEW` → user tests → `✅ APPROVED` or `↩ REFINE`.
A spec item marked `↩ REFINE` means the spec text itself has changed; the implementation must
be updated before returning to `👁 REVIEW`.

---

## 1. Purpose

`wt` is a terminal UI for comparing the current time across multiple timezones at a glance.
Target users: remote teams, travelers, open-source contributors, anyone who routinely asks
"what time is it there right now?"

### Non-Goals

- Calendar / scheduling (no events, no invites)
- Network time sync or NTP client
- Persistent storage beyond a flat config file

---

## 2. Core Concept: Time Columns  `✅`

> This is the single most critical correctness requirement. All previous implementations got this wrong.

### R-01 · `✅` · Column semantics

The table always has **24 columns**, one per hour (0–23), anchored to the **home timezone**
(the machine's detected local timezone, always column 0).

**Column `h` represents the moment in time when it is `h:00` in the home timezone on
`display_date`.**

Each row for a location shows the **local hour in that location's timezone at that same moment
in time** — not a fixed 0–23 progression.

**Concrete example — Home = CST (UTC−6), Seoul = KST (UTC+9):**

```
Column header:    00  01  02  …  14  15  …  23
Home (CST) row:   00  01  02  …  14  15  …  23   ← always 0..23 by definition
Seoul (KST) row:  15  16  17  …  05  06  …  14   ← shifted +15h (KST is UTC+9, CST is UTC-6)
Vienna (CET) row: 07  08  09  …  21  22  …  06   ← shifted +7h
```

When home is at 00:00 CST (= 06:00 UTC), Seoul is at 15:00 KST and Vienna is at 07:00 CET.
When home is at 14:00 CST (= 20:00 UTC), Seoul is at 05:00 KST *next day* and Vienna at 21:00 CET.

### R-02 · `✅` · Implementation algorithm

For each column `h` (0–23):

1. Take the home timezone's local time `h:00` on `display_date`.
2. Convert to a UTC instant. For DST ambiguous hours (fall-back): use `.earliest()`.
   For DST non-existent hours (spring-forward): use `.latest()`. Never `.expect()`.
3. For each location row: convert that UTC instant to the location's local datetime.
4. The cell displays `local_datetime.hour()` and colors based on that local hour's period.
5. Weekend detection uses `local_datetime.date_naive().weekday()` for that row.

### R-03 · `✅` · Current-hour highlight

When `display_date == today`, the column where `home_hour == Local::now().hour()` is
highlighted across **all** rows (inverted/bold modifier on top of period background).
When navigating away from today, no column is highlighted.

### R-04 · `✅` · DST safety

`home_to_utc` must never panic. Use `.earliest()` / `.latest()` fallbacks for all chrono
`MappedLocalTime` results. See R-02.

---

## 3. Rows

### R-05 · `✅` · Home row (row 0)

- Always derived from the **machine's local timezone**, auto-detected via `chrono::Local`.
- Never relies on the first `[[locations]]` config entry to determine the home timezone.
- Shown first, marked with `🏠`.
- Display name: use `home_name` from config if set; otherwise use the IANA timezone identifier
  (e.g., `"America/Chicago"`).
- Home row columns are always 00–23 (by definition of the anchor in R-01).

### R-06 · `✅` · Location rows (rows 1..n)

- One row per resolved location (see §6 for resolution order), in order.
- Each cell shows the local hour per R-02.
- Background color reflects the **local** day period of that cell (not the home's period).
- The "Now" column shows current local time in that timezone (see R-08).
- The "Δ" column shows offset relative to home (see R-09).

### R-07 · `✅` · Date indicator in Now column

Each row's "Now" cell shows:
- `HH:MM TZ` when the current local date matches `display_date` in the home timezone.
- `HH:MM TZ ↑` when the local date is **one day ahead** of display_date (next day).
- `HH:MM TZ ↓` when the local date is **one day behind** display_date (previous day).
- `HH:MM TZ +N` / `HH:MM TZ -N` for larger differences (N days).

This satisfies the original requirement: "name and location to be shown, along with the
current time **and date**."

---

## 4. Offset Column (Δ)  `✅`

### R-08 · `✅` · Δ column definition

Between the Location column and the Now column, display a narrow **Δ** column showing the
offset in whole hours between that row's timezone and the home timezone at the current moment.

- Format: `+Nh` or `-Nh` or `±0h` (e.g., `+15h`, `-3h`, `±0h`).
- Computed at render time from `Local::now()` (reflects DST in effect now).
- Home row always shows `±0h`.
- Column width: 5 chars.

---

## 5. Color Zones  `✅`

### R-09 · `✅` · Period-to-color mapping (theme-agnostic)

Each cell's background is determined by the **local hour displayed in that cell**:

| Local hour range | Period | base16 slot | Role |
|-----------------|--------|-------------|------|
| 20–23, 0–4 | **Night** | `base01` | Slightly off-background — dark in dark themes, slightly shaded in light themes |
| 5–6 | **Dawn** | `base09` | Orange accent |
| 7–17 | **Day** | `base0A` | Yellow accent |
| 18–19 | **Dusk** | `base08` | Red accent |

**Why accent colors?** base08–base0F are chosen by theme authors to be clearly visible against
both dark (`base00` ≈ black) and light (`base00` ≈ white) backgrounds. They work in all
compliant base16 themes. Hardcoding RGB values (e.g., Catppuccin Mocha hex codes) is not
acceptable — those values are only the default, not the specification.

**Text contrast:** Cell foreground text uses `base00` on accent-background cells (Dawn/Day/Dusk).
For Night cells (`base01` background) use `base04` (dark foreground complement). The
implementation may detect theme polarity (light vs dark by checking if `base00` luminance > 128)
and swap `base00`/`base07` accordingly if needed for contrast.

### R-10 · `✅` · Weekend foreground

Weekend cells (local date is Saturday or Sunday) render their hour number in `base0B` (green
accent) regardless of day period. Background color remains the period color.

### R-11 · `✅` · Current-hour cell highlight

The current-hour column cells (per R-03) get `REVERSED` applied on top of period background.
For the header row in the same column: use `base0D` (blue accent) as background and `base00`
as foreground, plus `BOLD`.

---

## 6. Configuration  `✅`

### R-12 · `✅` · Config file location

```
~/.config/worldtime/config.toml
```

Respects `$XDG_CONFIG_HOME` via the `dirs` crate.

### R-13 · `✅` · Config format

```toml
# Optional: display name for the home (local) timezone row.
# If absent, the IANA timezone string is used as the display label.
home_name = "Home"

# Optional: 2-character code shown in the home column header.
# If absent, derived from the first two characters of home_name (uppercased), or "HO".
# home_code = "HO"

# Optional: path or HTTPS URL to an ICS file for holiday markers.
# Example: Google's "US Holidays" calendar (see §13 backlog item HOL-01).
# holidays_ics = "https://calendar.google.com/calendar/ical/.../basic.ics"
# holidays_ics = "~/.local/share/holidays/us-holidays.ics"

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

Each `[[locations]]` entry:
- `name` (string, required): display label.
- `timezone` (string, required): IANA identifier.

### R-14 · `✅` · Location resolution order

Locations for rows 1..n are resolved as follows (later steps override earlier):

1. **Built-in defaults** (when no config `[[locations]]` exist):
   - Seoul (`Asia/Seoul`)
   - Mexico City (`America/Mexico_City`)
   - Vienna (`Europe/Vienna`)

2. **Config `[[locations]]`**: if present (≥ 1 entry), **replaces** built-in defaults entirely.
   An empty config file (no `[[locations]]`) keeps defaults.

3. **CLI `--add`** (§7): appends to the list from step 1 or 2.

4. **CLI `--locations`** (§7): replaces the entire non-home list (ignores config and defaults).

### R-15 · `✅` · Auto-scaffold default config

On first run, if `~/.config/worldtime/config.toml` does not exist, create it containing the
built-in defaults (Seoul, Mexico City, Vienna) with comments. Print a notice to stderr.
The file uses the format shown in R-13.

**This file must not hard-code Kansas City or León, Mx.** Those are the author's personal
config entries, not the application defaults.

---

## 7. CLI Interface  `✅`

### R-16 · `✅` · `--help` and `--version`

```
wt [OPTIONS]

OPTIONS:
  -h, --help                    Print help and exit
  -V, --version                 Print version (from Cargo.toml) and exit
```

### R-17 · `✅` · `--add`

```
  --add <TZ>[,<TZ>...]          Append timezones to the location list
                                e.g.: wt --add Europe/London,Asia/Tokyo
```

Parses each comma-separated value as an IANA timezone string. If unrecognised, performs a
fuzzy search over all known IANA timezone names and suggests the closest match(es); if nothing
is close, prints an error to stderr and exits 1. Appends a `Location` with `name = timezone`.

### R-18 · `✅` · `--locations`

```
  --locations <TZ>[,<TZ>...]    Replace the non-home location list entirely
                                e.g.: wt --locations UTC,America/New_York
```

Same parsing/validation as `--add`. Overrides config and defaults.

### R-19 · `✅` · Interactive keys

```
KEYS:
  ← / →          Scroll location columns left/right
  [ / ]          Previous / next day
  ↑ / ↓          Move focused hour row
  t               Jump to today / current hour
  q / Ctrl+C     Quit
  ? / h           Show help overlay
```

---

## 8. Weekend Detection & Conflict Indicator  `✅`

### R-20 · `✅` · Weekend definition

A cell is "on a weekend" if `local_datetime.date_naive().weekday()` is Saturday or Sunday,
where `local_datetime` is computed per R-02 (home-timezone-anchored UTC instant).

### R-21 · `✅` · Conflict indicator

For each column `h`, if **any** row is on a weekend while **any other** row is on a weekday
(at the same UTC instant computed per R-02), the conflicting cells of that column show `⚠`
instead of the local hour number.

**The UTC instant for column `h` must be the same anchor used in R-02 (home timezone local
time `h:00` → UTC), not raw UTC midnight.**

### R-22 · `✅` · Conflict styling

Conflicting cells: `⚠` label, period background color retained, `base00` (very dark, max
contrast against `base08` Dusk background) foreground.

---

## 9. Calendar Footer  `✅`

### R-23 · `✅` · Date navigation footer

Displayed at bottom (height 3, bordered). Shows 5 consecutive dates centered on `display_date`:

```
◀  Mon 09   Tue 10   [Sat 14 ★]   Sun 15   Mon 16  ▶    []:day  ↑↓:row  ←→:col  t:today  q:quit  ?:help
```

- Current `display_date`: `REVERSED + BOLD`.
- Today: marked with `★`.
- `◀` / `▶`: visual affordances for `[` / `]` keys.

---

## 10. UI Layout  `✅`

### R-25 · `✅` · Default View

Locations are **columns**; hours are **rows**. The view shows all 24 hour-rows for the current
`display_date`, with locations spread across the top as column headers.

```
┌── title bar (height 1) ─────────────────────────────────────────────────────────────────┐
│  wt — World Time                                            Sat 2026-03-14              │
├── table (fills remaining height, scrollable) ───────────────────────────────┤
│  Hr │ 🏠 HO       │ SE          │ MX          │ VI         │  …                        │
│     │ ±0h  14:32  │ +15h 05:32↑ │  ±0h 14:32  │ +7h 21:32  │                          │
│ ────┼─────────────┼─────────────┼─────────────┼────────────┤                          │
│  00 │     00      │     15      │     00      │    07      │                          │
│  01 │     01      │     16      │     01      │    08      │                          │
│  …  │     …       │      …      │      …      │     …      │                          │
│ [14]│    [14]     │     [05]    │    [14]     │   [21]     │  ← current-hour row      │
│  15 │     15      │     06      │     15      │    22      │                          │
│  …  │     …       │      …      │      …      │     …      │                          │
│  23 │     23      │     14      │     23      │    06      │                          │
├── calendar footer (height 3) ───────────────────────────────────────────────────────────┤
│  ◀  Wed 11   Thu 12  [Sat 14 ★]  Sun 15   Mon 16  ▶   []:day  ↑↓:row  ←→:col  t:today │
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

The table scrolls:
- **Vertically**: if the terminal height is not tall enough to show all 24 hour-rows, the
  table scrolls to keep the current-hour row (or focused row) visible. `↑` / `↓` move
  the focused row; `[` / `]` change the day (see R-39).
- **Horizontally**: if there are more locations than the terminal width can show, `←` / `→`
  scroll the location columns. The `Hr` row-header column is always pinned (never scrolls).

### R-34 · `✅` · Column header structure (two rows)

Each location column has a **two-row header**:

- **Row 1 (name):** the location `code` field (2-char) prefixed with `🏠` for the home column.
  If `code` is absent, use the first two characters of `name` (uppercased). The home column
  always uses `🏠` + first-two of `home_name` (or `HO` if not set).
- **Row 2 (subheader):** `<Δ>  <HH:MM><↑↓>` — the offset and current local time for that
  location, formatted as per R-08 (Δ) and R-07 (date indicator). Width matches column width.

Column widths are uniform: **6 characters** each (enough for `+15h` + space + `HH:MM`
subheader). The `Hr` column is **4 characters** wide.

### R-35 · `✅` · `code` config field

Each `[[locations]]` entry may include an optional `code` field (string, max 2 chars):

```toml
[[locations]]
name = "Seoul"
timezone = "Asia/Seoul"
code = "SE"

[[locations]]
name = "Mexico City"
timezone = "America/Mexico_City"
code = "MX"
```

If `code` is absent, the display falls back to the first two characters of `name` (uppercased).
The home row's code is derived from the optional top-level `home_code` config field; if absent,
falls back to the first two characters of `home_name` (uppercased), or `"HO"` if `home_name`
is also not set.

### R-36 · `✅` · Hour rows

Each row `h` (0–23) shows:

- **`Hr` cell:** the home-timezone hour `h`, zero-padded to 2 digits. The current-hour row
  (when `display_date == today`) is highlighted: `REVERSED + BOLD`.
- **Each location cell:** the local hour at that UTC instant (per R-02), zero-padded.
  Cell background = period color per R-09. Weekend foreground = `base0B` per R-10.
  Current-hour cell highlight = `REVERSED` per R-11 and R-03.
  Conflict indicator `⚠` per R-21.

### R-39 · `✅` · Navigation keys

| Key | Action |
|-----|--------|
| `↑` / `↓` | Move focused hour row (vertical scroll) |
| `←` / `→` | Scroll location columns left/right (horizontal scroll) |
| `[` | Previous day |
| `]` | Next day |
| `t` | Jump to today, focus current-hour row |
| `q` / Ctrl+C | Quit |
| `?` / `h` | Help overlay |

### R-40 · `✅` · Vertical scroll behavior

When the terminal height is not tall enough to display all 24 hour-rows simultaneously:

- The view scrolls so the **focused row** is always visible.
- On startup (or `t`): scroll to show the current-hour row.
- The focused row is highlighted with `REVERSED + BOLD` on the `Hr` cell.
- Scrolling does not change `display_date`; day changes are only via `[` / `]`.

### R-41 · `✅` · Horizontal scroll behavior

When the number of location columns exceeds the available terminal width:

- The **`Hr` column is always pinned** at the left edge.
- `←` / `→` scroll the location columns one column at a time.
- A scroll position indicator (e.g., `◀` / `▶` at the edges of the header row) shows when
  more columns exist off-screen to the left or right.

---

## 11. Theme / base16 Integration  `✅`

### R-27 · `✅` · Default palette

Default: **Catppuccin Mocha** (dark theme). Used when no env vars are set.

### R-28 · `✅` · Override via environment

Read `BASE16_COLOR_00` through `BASE16_COLOR_0F` env vars (6-char hex, with or without `#`).
Missing or malformed entries fall back to the default per slot.

`BASE16_THEME` (theme name) and `NIX_COLORS_SCHEME` are recognized for future named-theme
lookup but are not yet resolved to palette values — deferred to a future release.

### R-29 · `✅` · Semantic palette mapping

| base16 slot | Semantic |
|-------------|----------|
| `base00` | Default background; conflict `⚠` foreground (max contrast on Dusk bg) |
| `base01` | Night cell background |
| `base04` | Muted/dim foreground (night cell text) |
| `base05` | Default foreground |
| `base08` | Dusk cell background |
| `base09` | Dawn cell background |
| `base0A` | Day cell background |
| `base0B` | Weekend foreground |
| `base0D` | Current-hour header highlight background |

### R-30 · `✅` · nix-colors home-manager integration

```nix
home.sessionVariables = lib.mapAttrs'
  (name: value: lib.nameValuePair "BASE16_COLOR_${name}" value)
  config.colorScheme.palette;
```

---

## 12. Distribution  `✅`

### R-31 · `✅` · Nix flake

```sh
nix run github:abcsds/worldtime --          # no args
nix run github:abcsds/worldtime -- --add Europe/London   # with args
```

Flake exposes `packages.default` via `rustPlatform.buildRustPackage`.
`Cargo.lock` and `flake.lock` must both be committed.
`.cargo/` directory (local Nix linker overrides) must be gitignored.

### R-32 · `✅` · Cargo install

```sh
cargo install --git https://github.com/abcsds/worldtime
```

---

## 13. Known Defects  `(open)`

Items that must be fixed before any requirement can move to `✅ APPROVED`.

| ID | Severity | Status | Description | Spec ref |
|----|----------|--------|-------------|----------|
| B1 | Blocker | `✅` | `hour_cells()` built each hour in LOCAL time per timezone — all rows showed identical 0–23, no shifting. Fixed: replaced by `home_anchored_row()`. | R-01, R-02 |
| B2 | Blocker | `✅` | `weekend_conflicts()` anchored on raw UTC midnight, not home-TZ local time — conflict columns misaligned with displayed cells. Fixed: rewrote using `home_to_utc`. | R-21 |
| B3 | Blocker | `✅` | `.single().expect()` in `hour_cells` panicked on DST transition dates. Fixed: `hour_cells` removed; `home_to_utc` uses `.earliest()` fallbacks and handles spring-forward gap. | R-04 |
| B4 | Blocker | `✅` | Home row is the first config entry, not the machine's detected local timezone | R-05 |
| B5 | Major | `✅` | Default scaffold still writes Kansas City + León, Mx; should write Seoul, Mexico City, Vienna | R-15 |
| B6 | Major | `✅` | `Δ` offset column not implemented | R-08 |
| B9 | Minor | `✅` | `home_name` config key not parsed or displayed | R-05, R-13 |
| B10 | Minor | `✅` | Help overlay (`?`/`h`) is a no-op stub | R-19 |
| B11 | Minor | `✅` | `.cargo/config.toml` (local Nix linker) not gitignored | R-31 |
| B13 | Minor | `✅` | Date indicator (↑/↓) missing from Now column | R-07 |
| B14 | Minor | `✅` | `home_timezone` config field parsed but never wired up | R-05 |

---

## 14. Backlog

Features not in scope for v1.0 but tracked for future work.

| ID | Feature | Notes |
|----|---------|-------|
| F-01 | `--live` mode | Auto-refresh every 60 s; blinking cursor at current hour |
| F-02 | `--json` output | Machine-readable table for piping to `jq` |
| F-03 | `--12h` / `--24h` | AM/PM toggle (default 24 h) |
| F-04 | `/` in-TUI fuzzy search | Add a temporary row by IANA zone name without restarting |
| F-05 | DST transition warning | Flag upcoming DST transitions within 7 days in the footer |
| HOL-01 | ICS holiday config | `holidays_ics` config key (path or HTTPS URL); marks holidays on calendar footer row; support Google Calendar `.ics` links |
| F-06 | Mouse support | Click calendar footer dates / hours to navigate |
| F-07 | tmux status-bar | `--tmux`: compact single-line output for tmux `status-right` |
| F-08 | Zellij integration | `--zellij`: output compatible with Zellij status bar plugin format; document as a Zellij plugin configuration example |
| F-09 | Nerd Font icons | Moon 󰽥 / sun  / cloud  per period with graceful ASCII fallback (detect `TERM` / `NERD_FONTS`) |
| F-10 | Config hot-reload | Watch config file with inotify; re-render on change without restart |
| F-11 | Starship module | Document `custom.wt` block in Starship config to show current home time |
| F-12 | `--location` filter | Show only one row by name; useful for scripts |
