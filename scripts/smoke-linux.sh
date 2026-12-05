#!/usr/bin/env bash
set -euo pipefail

archive=$(realpath -- "${1:?Pass the Linux release tarball}")
repository=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
work=$(mktemp -d)
server=
proxy=
cleanup() {
    if [[ -n "$server" ]]; then kill -TERM "$server" 2>/dev/null || true; wait "$server" || true; fi
    if [[ -n "$proxy" ]]; then kill -TERM "$proxy" 2>/dev/null || true; wait "$proxy" || true; fi
    rm -rf -- "$work"
}
trap cleanup EXIT

(cd -- "$(dirname -- "$archive")" && sha256sum --check "$(basename -- "$archive").sha256")
mkdir -- "$work/package" "$work/state"
mkdir -m 0750 -- "$work/run"
tar -xzf "$archive" -C "$work/package"
export OPENHOLDEM_PUBLIC_ORIGIN=https://127.0.0.1:3443
export OPENHOLDEM_SOCKET="$work/run/http.sock"
export OPENHOLDEM_DB_PATH="$work/state/openholdem.sqlite"

readelf -l "$work/package/openholdem" > "$work/segments"
if grep -q 'INTERP' "$work/segments"; then
    printf 'The Linux release has a dynamic loader\n' >&2
    exit 1
fi

start_server() {
    "$work/package/openholdem" --server &
    server=$!
    for attempt in {1..100}; do
        if curl -fsS --unix-socket "$OPENHOLDEM_SOCKET" -H 'X-OpenHoldem-Client-IP: 127.0.0.1' http://localhost/ -o /dev/null 2>/dev/null; then
            return
        fi
        kill -0 "$server"
        sleep .1
    done
    return 1
}

start_server
[[ "$(stat -c '%a' "$OPENHOLDEM_SOCKET")" == 660 ]]
[[ "$(curl -sS --unix-socket "$OPENHOLDEM_SOCKET" -o /dev/null -w '%{http_code}' http://localhost/)" == 400 ]]
cat > "$work/Caddyfile" <<EOF
{
    admin off
    auto_https disable_redirects
    skip_install_trust
}
$OPENHOLDEM_PUBLIC_ORIGIN {
    tls internal
    reverse_proxy unix/$OPENHOLDEM_SOCKET {
        header_up X-OpenHoldem-Client-IP {remote_host}
    }
}
EOF
XDG_DATA_HOME="$work/caddy-data" XDG_CONFIG_HOME="$work/caddy-config" \
    caddy run --config "$work/Caddyfile" --adapter caddyfile &
proxy=$!
for attempt in {1..100}; do
    if curl -kfsS "$OPENHOLDEM_PUBLIC_ORIGIN/" -o /dev/null 2>/dev/null; then break; fi
    kill -0 "$proxy"
    sleep .1
done
curl -kfsS -D "$work/headers" -H 'X-OpenHoldem-Client-IP: ignored' \
    "$OPENHOLDEM_PUBLIC_ORIGIN/api/v1/session" -o /dev/null
grep -qiE '^set-cookie: __Host-openholdem=.*; Secure' "$work/headers"

export OPENHOLDEM_SMOKE_E2E="$repository/e2e"
cat > "$work/playwright.config.mjs" <<'EOF'
export default {
    testDir: process.env.OPENHOLDEM_SMOKE_E2E,
    tsconfig: process.env.OPENHOLDEM_SMOKE_E2E + "/tsconfig.json",
    testMatch: "**/played-hand.spec.ts",
    use: {
        baseURL: process.env.OPENHOLDEM_PUBLIC_ORIGIN,
        browserName: "chromium",
        ignoreHTTPSErrors: true,
    },
};
EOF
(cd -- "$repository/frontend" && npm exec -- playwright test --config "$work/playwright.config.mjs")

kill -TERM "$server"
wait "$server"
server=
[[ ! -e "$OPENHOLDEM_SOCKET" ]]
start_server
python3 - <<'PY'
import os
import sqlite3
with sqlite3.connect(os.environ["OPENHOLDEM_DB_PATH"]) as connection:
    assert connection.execute("SELECT COUNT(*) FROM users").fetchone()[0] == 2
    assert connection.execute("SELECT COUNT(*) FROM completed_hands").fetchone()[0] >= 1
PY
