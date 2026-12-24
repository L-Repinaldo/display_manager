#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/out"
cat > "$tmp/bin/hyprctl" <<'MOCK'
#!/usr/bin/env bash
cat <<'JSON'
[{"name":"eDP-1","width":1920,"height":1080,"refreshRate":60,"disabled":false},{"name":"HDMI-A-1","width":2560,"height":1440,"refreshRate":59.94,"disabled":false}]
JSON
MOCK
chmod +x "$tmp/bin/hyprctl"
export PATH="$tmp/bin:$PATH"
bash "$ROOT/display-mode.sh" generate extend '' "$tmp/out/monitors.lua" >/dev/null
[[ "$(grep -c 'hl.monitor({' "$tmp/out/monitors.lua")" -eq 2 ]]
! grep -q 'mirror =' "$tmp/out/monitors.lua"
bash "$ROOT/display-mode.sh" generate mirror eDP-1 "$tmp/out/monitors.lua" >/dev/null
grep -q 'mirror = "eDP-1"' "$tmp/out/monitors.lua"
[[ "$(grep -c 'mirror =' "$tmp/out/monitors.lua")" -eq 1 ]]
if bash "$ROOT/display-mode.sh" generate mirror absent "$tmp/out/invalid.lua" >/dev/null 2>&1; then exit 1; fi
printf 'display-mode script tests passed\n'
