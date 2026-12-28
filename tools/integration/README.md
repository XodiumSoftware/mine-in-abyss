# Integration harness

Boots a pinned, compatible Pumpkin server with the release `mine_in_abyss.wasm`
and checks real plugin loading, event and command registration, and creation of
all eight layer worlds. The server runs only in `target/integration/server/`;
local `.server/` data and authored maps are never used.

## Running it

```bash
just integration
```

Or invoke the runner after `just build`:

- Linux/macOS: `bash tools/integration/run.sh`
- Windows: `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/integration/run.ps1`

Server binaries are cached by release and platform under
`target/integration-cache/`. Changing the pinned tag or platform downloads a new
binary; repeated runs otherwise reuse the cache. Failed runs retain server logs
under `target/integration/logs/`.

## Pinning

`server.toml` pins a server release whose tag shares the `pumpkin-plugin-api`
version prefix in `Cargo.lock`. Update both when adopting a newer API.

## CI

The integration job runs on main pushes and manual dispatches, gates nightly
releases, and uploads logs on failure.
