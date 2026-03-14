# wt — World Time

A terminal tool for comparing multiple timezones at a glance. Designed for remote teams, travelers, and open-source contributors who need to reason about "what time is it there right now?"

## Features

- Timezone comparison table with day/night color coding (Dawn / Day / Dusk / Night)
- Current hour highlighted across all rows
- Weekend detection with distinct color; cross-timezone weekend/weekday conflicts marked with ⚠
- Calendar footer to browse previous and next days (← →)
- base16 / nix-colors theme support via environment variables
- Auto-scaffolds `~/.config/worldtime/config.toml` on first run

## Install

### Nix (recommended)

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
# Optional: override auto-detected home timezone
# home_timezone = "America/Chicago"

[[locations]]
name = "Kansas City"
timezone = "America/Chicago"

[[locations]]
name = "León, Mx"
timezone = "America/Mexico_City"
```

Add as many `[[locations]]` entries as you need. Timezone names use the [IANA tz database](https://en.wikipedia.org/wiki/List_of_tz_database_time_zones) format (e.g. `Europe/Berlin`, `Asia/Tokyo`).

## Key Bindings

| Key | Action |
|-----|--------|
| `←` / `→` | Previous / next day |
| `t` | Jump to today |
| `q` / `Ctrl+C` | Quit |
| `?` / `h` | Help (coming soon) |

## nix-colors / base16 Theme

Set `BASE16_COLOR_00` through `BASE16_COLOR_0F` environment variables to override the default [Catppuccin Mocha](https://github.com/catppuccin/base16) palette. Each value should be a 6-character hex string (with or without `#`).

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
