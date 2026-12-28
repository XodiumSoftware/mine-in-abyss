#!/usr/bin/env bash
# Boots the pinned server in an isolated directory and checks the real host loads
# the release plugin, registers its handlers, and makes every layer world available.
# Requires curl and a release WASM built with `just build`.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MANIFEST="$ROOT/tools/integration/server.toml"
WORK="$ROOT/target/integration"
LOGS="$WORK/logs"
PLUGIN_NAME="mine_in_abyss"

manifest_value() {
    grep -E "^$1" "$MANIFEST" | head -n1 | sed -E 's/^[^=]*=\s*"?([^"]*)"?.*/\1/'
}

TAG="$(manifest_value tag)"
TIMEOUT="$(manifest_value startup_timeout_secs)"

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64)  ASSET="pumpkin-X64-Linux" ;;
    Linux-aarch64) ASSET="pumpkin-ARM64-Linux" ;;
    Darwin-arm64)  ASSET="pumpkin-ARM64-macOS" ;;
    *) echo "Unsupported host: $(uname -s)-$(uname -m)" >&2; exit 2 ;;
esac

WASM="$ROOT/target/wasm32-wasip3/release/$PLUGIN_NAME.wasm"
if [ ! -f "$WASM" ]; then
    echo "Release WASM not found at $WASM. Run 'just build' first." >&2
    exit 1
fi

rm -rf "$WORK"
mkdir -p "$WORK/server/plugins" "$LOGS"

BASE_URL="https://github.com/Pumpkin-MC/Pumpkin/releases/download/$(echo "$TAG" | sed 's/+/%2B/g')"
CACHE="$ROOT/target/integration-cache/$TAG"
CACHED_BIN="$CACHE/$ASSET"
SERVER_BIN="$WORK/server/pumpkin"

if [ -f "$CACHED_BIN" ]; then
    echo "Using cached Pumpkin $TAG ($ASSET)..."
else
    echo "Downloading Pumpkin $TAG ($ASSET)..."
    mkdir -p "$CACHE"
    curl -fsSL -o "$CACHED_BIN.tmp" "$BASE_URL/$ASSET"
    mv "$CACHED_BIN.tmp" "$CACHED_BIN"
fi
cp "$CACHED_BIN" "$SERVER_BIN"
chmod +x "$SERVER_BIN"
cp "$WASM" "$WORK/server/plugins/$PLUGIN_NAME.wasm"

# This server owns only its isolated test directory; no local layer worlds are used.
echo "Starting server (timeout ${TIMEOUT}s)..."
pushd "$WORK/server" >/dev/null
set +e
timeout "$TIMEOUT" "$SERVER_BIN" >"$LOGS/server.log" 2>&1 &
SERVER_PID=$!

loaded=0
for _ in $(seq 1 "$TIMEOUT"); do
    if grep -q "Mine In Abyss loaded" "$LOGS/server.log" 2>/dev/null; then
        loaded=1
        break
    fi
    if ! kill -0 "$SERVER_PID" 2>/dev/null; then
        break
    fi
    sleep 1
done

kill "$SERVER_PID" 2>/dev/null
wait "$SERVER_PID" 2>/dev/null
popd >/dev/null
set -e

fail() {
    echo "FAIL: $1" >&2
    echo "Server log retained at $LOGS/server.log" >&2
    tail -n 40 "$LOGS/server.log" >&2
    exit 1
}

[ "$loaded" -eq 1 ] || fail "plugin did not report a successful load"
grep -q "Worlds: 8 layer world(s) available" "$LOGS/server.log" || fail "not all layer worlds were created"
grep -q "Registered 11 event(s)" "$LOGS/server.log" || fail "event handlers were not registered"
grep -q "Registered 1 command(s)" "$LOGS/server.log" || fail "command handler was not registered"

if grep -qiE "panic|plugin error|failed to load plugin" "$LOGS/server.log"; then
    fail "server log contains a panic or plugin load error"
fi

echo "PASS: plugin loaded, eight layer worlds created, handlers registered, no load errors."
echo "Logs: $LOGS/server.log"
