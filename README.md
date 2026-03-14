# wt — World Time

A terminal UI for comparing multiple timezones at a glance. Designed for remote teams, travelers, and open-source contributors who need to reason about "what time is it there right now?"

## Features

- Locations as columns, hours as rows — see all 24 hours for every timezone at once
- Day/night color coding (Dawn / Day / Dusk / Night)
- Current hour highlighted across all columns
- Weekend detection with distinct color; cross-timezone weekend/weekday conflicts marked with ⚠
- Calendar footer to browse previous and next days (`[` `]`)
- base16 / nix-colors theme support via environment variables
- Auto-scaffolds `~/.config/worldtime/config.toml` on first run

## Install

### Nix

```sh
nix run github:abcsds/worldtime
```

Or add to your NixOS/home-manager config:
```nix
environment.systemPackages = [
  (builtins.getFlake "github:abcsds/worldtime").packages.${system}.default
];
```

### Cargo

```sh
cargo install --git https://github.com/abcsds/worldtime
```

## Configuration

On first run, `wt` creates `~/.config/worldtime/config.toml`:

```toml
# Optional: display name for the home (local) timezone row
# home_name = "Home"

# Optional: override auto-detected home timezone
# home_timezone = "America/Chicago"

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

Add as many `[[locations]]` entries as you need. Timezone names use the [IANA tz database](https://en.wikipedia.org/wiki/List_of_tz_database_time_zones) format (e.g. `Europe/Berlin`, `Asia/Tokyo`).

You may also add a `code` field (up to 2 characters) to each location for a custom column abbreviation:

```toml
[[locations]]
name = "Seoul"
timezone = "Asia/Seoul"
code = "SE"
```

You may also set `home_code` in the top-level config to customize the home column abbreviation (default: first 2 chars of `home_name`):

```toml
# Optional: custom 2-char code for the home column header
# home_code = "HM"
```

## Key Bindings

| Key | Action |
|-----|--------|
| `↑` / `↓` | Move focused hour row |
| `←` / `→` | Scroll location columns |
| `[` / `]` | Previous / next day |
| `t` | Jump to today / current hour |
| `q` / `Ctrl+C` | Quit |
| `?` / `h` | Help overlay |

## CLI Options

```
wt --date 2026-01-01                  # start on a specific date
wt --add Europe/London,Asia/Tokyo     # append timezones
wt --locations UTC,America/New_York   # replace location list entirely
wt --version
wt --help
```

## nix-colors / base16 Theme

Set `BASE16_COLOR_00` through `BASE16_COLOR_0F` environment variables to override the default palette. Each value should be a 6-character hex string (with or without `#`).

Example with [nix-colors](https://github.com/Misterio77/nix-colors):
```nix
home.sessionVariables = lib.mapAttrs'
  (name: value: lib.nameValuePair "BASE16_COLOR_${name}" value)
  config.colorScheme.palette;
```

## Development

```sh
git clone https://github.com/abcsds/worldtime
cd worldtime
cargo test
cargo run
```

## License

MIT
