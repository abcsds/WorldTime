#!/usr/bin/env python3
"""
Fetches all base16 scheme YAMLs from the community repos listed in
chriskempson/base16-schemes-source/list.yaml and compiles them into
a single themes.json file for use in the wt demo page.

Classifies each theme as dark or light by checking if base00 luminance < 0.5.

Usage:
    python3 docs/fetch_themes.py
Output:
    docs/themes.json
"""

import json
import re
import time
import urllib.request
import urllib.error
from typing import Optional

# ── known raw GitHub repo paths for each scheme family ──────────────────────
# Format: "slug": ["owner/repo", "branch", "path_prefix"]
# We'll enumerate common YAML filenames found in these repos.

SCHEME_REPOS = {
    "default":          ("chriskempson/base16-default-schemes",   "master", ""),
    "apprentice":       ("casonadams/base16-apprentice-scheme",   "main",   ""),
    "atelier":          ("atelierbram/base16-atelier-schemes",     "master", ""),
    "atlas":            ("ajlende/base16-atlas-scheme",           "master", ""),
    "black-metal":      ("metalelf0/base16-black-metal-scheme",   "master", ""),
    "brogrammer":       ("piggyslasher/base16-brogrammer-scheme", "master", ""),
    "brushtrees":       ("WhiteAbeLincoln/base16-brushtrees-scheme","master",""),
    "circus":           ("stepchowfun/base16-circus-scheme",      "master", ""),
    "classic":          ("detly/base16-classic-scheme",           "master", ""),
    "codeschool":       ("blockloop/base16-codeschool-scheme",    "master", ""),
    "colors":           ("hakatashi/base16-colors-scheme",        "master", ""),
    "cupertino":        ("Defman21/base16-cupertino",             "master", ""),
    "darcula":          ("casonadams/base16-darcula-scheme",      "main",   ""),
    "darkmoss":         ("avanzzzi/base16-darkmoss-scheme",       "master", ""),
    "darkviolet":       ("ruler501/base16-darkviolet-scheme",     "master", ""),
    "danqing":          ("CosmosAtlas/base16-danqing-scheme",     "main",   ""),
    "dirtysea":         ("tartansandal/base16-dirtysea-scheme",   "master", ""),
    "dracula":          ("dracula/base16-dracula-scheme",         "master", ""),
    "edge":             ("cjayross/base16-edge-schemes",          "master", ""),
    "equilibrium":      ("carloabelli/base16-equilibrium-scheme", "master", ""),
    "espresso":         ("alexmirrington/base16-espresso-scheme", "master", ""),
    "eva":              ("kjakapat/base16-eva-scheme",            "master", ""),
    "framer":           ("jssee/base16-framer-scheme",            "master", ""),
    "fruit-soda":       ("jozip/base16-fruit-soda-scheme",        "master", ""),
    "gigavolt":         ("Whillikers/base16-gigavolt-scheme",     "master", ""),
    "github":           ("Defman21/base16-github-scheme",         "master", ""),
    "gruber":           ("nimaipatel/base16-gruber",              "main",   ""),
    "gruvbox":          ("dawikur/base16-gruvbox-scheme",         "master", ""),
    "hardcore":         ("callerc1/base16-hardcore-scheme",       "master", ""),
    "heetch":           ("tealeg/base16-heetch-scheme",           "master", ""),
    "helios":           ("reyemxela/base16-helios-scheme",        "master", ""),
    "horizon":          ("michael-ball/base16-horizon-scheme",    "master", ""),
    "humanoid":         ("humanoid-colors/base16-humanoid-schemes","master",""),
    "ia":               ("aramisgithub/base16-ia-scheme",         "master", ""),
    "icy":              ("icyphox/base16-icy-scheme",             "master", ""),
    "kimber":           ("akhsiM/base16-kimber-scheme",           "master", ""),
    "materia":          ("Defman21/base16-materia",               "master", ""),
    "materialtheme":    ("ntpeters/base16-materialtheme-scheme",  "master", ""),
    "material-vivid":   ("joshyrobot/base16-material-vivid-scheme","master",""),
    "mellow":           ("gidsi/base16-mellow-scheme",            "master", ""),
    "mexico-light":     ("drzel/base16-mexico-light-scheme",      "master", ""),
    "nebula":           ("Misterio77/base16-nebula-scheme",       "main",   ""),
    "nord":             ("spejamchr/base16-nord-scheme",          "main",   ""),
    "nova":             ("gessig/base16-nova-scheme",             "master", ""),
    "onedark":          ("tilal6991/base16-onedark-scheme",       "master", ""),
    "one-light":        ("purpleKarrot/base16-one-light-scheme",  "master", ""),
    "outrun":           ("hugodelahousse/base16-outrun-schemes",  "master", ""),
    "papercolor":       ("jonleopard/base16-papercolor-scheme",   "master", ""),
    "pasque":           ("Misterio77/base16-pasque-scheme",       "main",   ""),
    "pinky":            ("b3nj5m1n/base16-pinky-scheme",         "main",   ""),
    "porple":           ("AuditeMarlow/base16-porple-scheme",     "master", ""),
    "purpledream":      ("archmalet/base16-purpledream-scheme",   "master", ""),
    "qualia":           ("isaacwhanson/base16-qualia-scheme",     "master", ""),
    "rebecca":          ("vic/base16-rebecca",                    "master", ""),
    "rose-pine":        ("edunfelt/base16-rose-pine-scheme",      "main",   ""),
    "sagelight":        ("cveldy/base16-sagelight-scheme",        "master", ""),
    "sakura":           ("Misterio77/base16-sakura-scheme",       "main",   ""),
    "sandcastle":       ("gessig/base16-sandcastle-scheme",       "master", ""),
    "shades-of-purple": ("ahmadawais/base16-shades-of-purple",   "master", ""),
    "silk":             ("misterio77/base16-silk-scheme",         "main",   ""),
    "snazzy":           ("h404bi/base16-snazzy-scheme",           "master", ""),
    "solarflare":       ("mnussbaum/base16-solarflare-scheme",    "master", ""),
    "solarized":        ("aramisgithub/base16-solarized-scheme",  "master", ""),
    "summercamp":       ("zoefiri/base16-summercamp",             "main",   ""),
    "summerfruit":      ("cscorley/base16-summerfruit-scheme",    "master", ""),
    "synth-midnight":   ("michael-ball/base16-synth-midnight-scheme","master",""),
    "tango":            ("Schnouki/base16-tango-scheme",          "master", ""),
    "tender":           ("DanManN/base16-tender-scheme",          "master", ""),
    "twilight":         ("hartbit/base16-twilight-scheme",        "master", ""),
    "unikitty":         ("joshwlewis/base16-unikitty",           "master", ""),
    "vice":             ("Thomashighbaugh/base16-vice-scheme",    "main",   ""),
    "vulcan":           ("andreyvpng/base16-vulcan-scheme",       "master", ""),
    "windows":          ("C-Fergus/base16-windows-scheme",        "master", ""),
    "woodland":         ("jcornwall/base16-woodland-scheme",      "master", ""),
    "xcode-dusk":       ("gonsie/base16-xcode-dusk-scheme",      "master", ""),
    "zenburn":          ("elnawe/base16-zenburn-scheme",          "master", ""),
}

RAW_BASE = "https://raw.githubusercontent.com"

def luminance(hex_color: str) -> float:
    """Return relative luminance [0..1] of a 6-char hex color."""
    hex_color = hex_color.lstrip("#")
    r, g, b = int(hex_color[0:2], 16), int(hex_color[2:4], 16), int(hex_color[4:6], 16)
    def lin(c):
        c /= 255.0
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)

def parse_yaml_scheme(text: str) -> Optional[dict]:
    """
    Parse a base16 YAML scheme (simple key: value format, no lists).
    Returns dict with 'name', 'author', 'dark', and base00-base0F hex strings.
    """
    data = {}
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if ":" in line:
            key, _, val = line.partition(":")
            key = key.strip()
            val = val.strip().strip('"').strip("'")
            data[key] = val

    # Validate required base16 slots
    slots = [f"base{i:02X}" if i >= 10 else f"base0{i}" for i in range(16)]
    # Normalise slot names (base0A vs base0a)
    normalised = {}
    for s in slots:
        for k, v in data.items():
            if k.lower() == s.lower():
                normalised[s] = v.lstrip("#").lower()
                break

    # Need at least base00 and base05 to render anything useful
    if "base00" not in normalised or "base05" not in normalised:
        return None

    # Fill missing slots with fallbacks
    for s in slots:
        if s not in normalised:
            normalised[s] = "888888"

    name = data.get("scheme", data.get("name", "Unknown"))
    author = data.get("author", "")
    dark = luminance(normalised["base00"]) < 0.25  # true dark background

    result = {"name": name, "author": author, "dark": dark}
    result.update(normalised)
    return result

def fetch_url(url: str) -> Optional[str]:
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "wt-theme-scraper/1.0"})
        with urllib.request.urlopen(req, timeout=10) as resp:
            return resp.read().decode("utf-8", errors="replace")
    except Exception:
        return None

def list_repo_yaml_files(owner_repo: str, branch: str) -> list[str]:
    """Use GitHub API to list YAML files in the repo root."""
    api_url = f"https://api.github.com/repos/{owner_repo}/git/trees/{branch}?recursive=0"
    text = fetch_url(api_url)
    if not text:
        return []
    try:
        data = json.loads(text)
        return [
            item["path"]
            for item in data.get("tree", [])
            if item["type"] == "blob" and item["path"].endswith(".yaml")
        ]
    except Exception:
        return []

def fetch_schemes_from_repo(slug: str, owner_repo: str, branch: str) -> list[dict]:
    """Fetch all .yaml scheme files from a GitHub repo."""
    yaml_files = list_repo_yaml_files(owner_repo, branch)
    if not yaml_files:
        # Fallback: try common filename patterns
        yaml_files = [f"{slug}.yaml", f"base16-{slug}.yaml"]

    schemes = []
    for fname in yaml_files:
        url = f"{RAW_BASE}/{owner_repo}/{branch}/{fname}"
        text = fetch_url(url)
        if not text:
            continue
        parsed = parse_yaml_scheme(text)
        if parsed:
            parsed["slug"] = re.sub(r"[^a-z0-9-]", "-", parsed["name"].lower())
            schemes.append(parsed)
        time.sleep(0.05)  # be gentle with GitHub

    return schemes

def main():
    all_schemes = []
    total = len(SCHEME_REPOS)
    for i, (slug, (owner_repo, branch, _)) in enumerate(SCHEME_REPOS.items(), 1):
        print(f"[{i:3d}/{total}] {slug} ({owner_repo}@{branch})")
        try:
            schemes = fetch_schemes_from_repo(slug, owner_repo, branch)
            print(f"         → {len(schemes)} scheme(s)")
            all_schemes.extend(schemes)
        except Exception as e:
            print(f"         ✗ ERROR: {e}")
        time.sleep(0.1)

    # Deduplicate by slug
    seen = {}
    deduped = []
    for s in all_schemes:
        key = s["slug"]
        if key not in seen:
            seen[key] = True
            deduped.append(s)

    # Sort: dark first, then by name
    deduped.sort(key=lambda s: (not s["dark"], s["name"].lower()))

    out_path = "docs/themes.json"
    with open(out_path, "w") as f:
        json.dump(deduped, f, indent=2)

    dark_count = sum(1 for s in deduped if s["dark"])
    light_count = len(deduped) - dark_count
    print(f"\n✓ {len(deduped)} themes written to {out_path}")
    print(f"  Dark: {dark_count}  Light: {light_count}")

if __name__ == "__main__":
    main()
