#!/usr/bin/env bash
# Runs a 010 Editor template on files headless and reports whether each read cleanly.
# Usage: scripts/010/check.sh header|record <files>...
#   header: inflated chapter headers (`aoe2rec-tools inflate`), with patterns/aoe2header.bt
#   record: .aoe2record files, with patterns/aoe2record.bt; VERSION_MAJOR from the name's
#           `v<major>` prefix (e.g. v66.6.aoe2record), else 68
# See AGENT.md "Testing the 010 templates": run outside any sandbox, with 010 Editor's
# single-instance option off; popups go to a hidden Xvfb display.
set -euo pipefail
kind=$1; shift
repo=$(cd "$(dirname "$0")/../.." && pwd)
editor=${EDITOR_010:-$HOME/tools/010editor/010editor}
ini="$HOME/.config/SweetScape/010 Editor.ini"
cfg="$HOME/.local/share/SweetScape/010 Editor/010Editor160.cfg"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -p "$ini" "$work/ini"; cp -p "$cfg" "$work/cfg"
cp "$repo/scripts/010/$kind.1sc" "$work/"
status=0
for file in "$@"; do
    file=$(realpath "$file")
    template="$repo/patterns/aoe2header.bt"
    if [ "$kind" = record ]; then
        major=$(basename "$file" | sed -nE 's/^v([0-9]+).*/\1/p'); major=${major:-68}
        mkdir -p "$work/t$major"
        sed "s/^local uint16 VERSION_MAJOR = 68;/local uint16 VERSION_MAJOR = $major;/" \
            "$repo/patterns/aoe2record.bt" > "$work/t$major/aoe2record.bt"
        cp "$repo/patterns/aoe2commands.bt" "$work/t$major/"
        template="$work/t$major/aoe2record.bt"
    fi
    out="$work/out"; rm -f "$out"
    (cd "$work" && env -u WAYLAND_DISPLAY QT_QPA_PLATFORM=xcb xvfb-run -a timeout 600 \
        "$editor" "$file" "-script:$kind.1sc:($template,$out)" -noui >/dev/null 2>&1) || true
    if [ ! -e "$out" ]; then
        echo "FAIL $file: no output (010 crashed or timed out)"; status=1; continue
    fi
    result=$(grep -E '^(END|CHAPTERS) ' "$out" || true)
    # "Empty structure": a per-player list that is empty; it stays so indices match players
    grep -vE 'Empty structure\.' "$out" > "$work/problems" || true
    problems=$(grep -cE '^\*ERROR|WARNING' "$work/problems" || true)
    ok=0
    case $kind in
        header) [[ $result =~ ^END\ ([0-9]+)\ OF\ ([0-9]+)$ ]] && [ "${BASH_REMATCH[1]}" = "${BASH_REMATCH[2]}" ] && ok=1 ;;
        record) [[ $result =~ BADCHAPTERS\ 0\ .*LAST\ 0xB159A4CE\ ENDPOS\ ([0-9]+)\ OF\ ([0-9]+)$ ]] \
                    && [ "${BASH_REMATCH[1]}" = "${BASH_REMATCH[2]}" ] && ok=1 ;;
    esac
    if [ $ok = 1 ] && [ "$problems" = 0 ]; then
        echo "ok   $file: $result"
    else
        echo "FAIL $file: ${result:-no result}, $problems errors/warnings"; status=1
        grep -m5 -E '^\*ERROR|WARNING' "$work/problems" | sed 's/^/     /' || true
    fi
done
cmp -s "$ini" "$work/ini" && cmp -s "$cfg" "$work/cfg" \
    || { echo "010 Editor's config changed during the run; copies were in $work" >&2; trap - EXIT; status=1; }
exit $status
