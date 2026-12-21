#!/usr/bin/env bash
# Record the README demo, one GIF per language, from demo.tape.
#
# Usage, from anywhere in the repository (takes about a minute):
#   nix develop -c cargo build --release
#   assets/demo/record.sh
#
# Kalk runs in a temporary home with the made-up courses in this directory, so
# real grades are never read, changed or shown.
set -euo pipefail

demo="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$demo/../.." && pwd)"

[[ -x "$root/target/release/kalk" ]] || {
    echo "Build Kalk first: nix develop -c cargo build --release" >&2
    exit 1
}

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Pinned to these fonts so every recording looks the same. DejaVu only fills in
# the braille that draws the edge of the disc.
fonts="$(nix build --no-link --print-out-paths nixpkgs#jetbrains-mono nixpkgs#dejavu_fonts)"
{
    echo '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig>'
    while read -r path; do echo "<dir>$path/share/fonts</dir>"; done <<< "$fonts"
    echo "<cachedir>$work/fontcache</cachedir></fontconfig>"
} > "$work/fonts.conf"
export FONTCONFIG_FILE="$work/fonts.conf"

# Chromium, which VHS draws with, refuses its sandbox to root.
if [[ "$(id -u)" -eq 0 ]]; then export VHS_NO_SANDBOX=true; fi

record() { # language as in config.json, suffix of the data file, output name
    local language="$1" data="$2" output="$3" home="$work/$2"
    mkdir -p "$home/.local/share/kalk"
    cp "$demo/demo.tape" "$home/"
    cp "$demo/data_$data.json" "$home/.local/share/kalk/data.json"
    cat > "$home/.local/share/kalk/config.json" <<JSON
{"language": "$language", "use_nerd_fonts": false, "start_on_home": true, "configured": true}
JSON
    (
        cd "$home"
        env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$home" COLORTERM=truecolor \
            PATH="$root/target/release:$PATH" \
            vhs demo.tape --quiet --output demo.gif
    )
    mv "$home/demo.gif" "$root/assets/$output"
    echo "assets/$output"
}
export -f record
export demo root work

nix shell nixpkgs#vhs -c bash -euo pipefail -c '
    record English en demo_en.gif & english=$!
    record Spanish es demo_es.gif & spanish=$!
    wait "$english"
    wait "$spanish"
'
