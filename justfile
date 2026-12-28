# The tools needed for local validation are documented in CONTRIBUTING.md.

[windows]
set shell := ["powershell.exe", "-NoProfile", "-Command"]

_default:
    @just --list

# Host target used to execute tests despite the default WASI build target.
_host := `rustc --print host-tuple`

lint:
    cargo clippy --locked --all-targets --all-features -- -W clippy::pedantic -D warnings

# The crate builds for wasm32-wasip3 by default, and those binaries import host
# functions only Pumpkin provides, so they cannot run here. The tests cover pure
# logic (layers, catalogues) and run on the host target instead.
test:
    cargo test --locked --lib --target {{ _host }}

fmt-check:
    cargo fmt --all -- --check

fmt:
    cargo fmt --all

build:
    cargo build --locked --release

[unix]
build-copy: build
    mkdir -p .server/plugins
    sh -c 'set -- target/wasm32-wasip3/release/*.wasm; if [ "$#" -ne 1 ]; then echo "expected exactly one *.wasm in target/wasm32-wasip3/release, found $#" >&2; exit 1; fi; cp "$1" .server/plugins/; echo "Copied $1 -> .server/plugins/"'

[windows]
build-copy: build
    New-Item -ItemType Directory -Force -Path .server/plugins | Out-Null; & { $wasm = @(Get-ChildItem target/wasm32-wasip3/release/*.wasm); if ($wasm.Count -ne 1) { throw "expected exactly one *.wasm in target/wasm32-wasip3/release, found $($wasm.Count)" }; Copy-Item $wasm[0].FullName .server/plugins/ -Force; Write-Host "Copied $($wasm[0].FullName) -> .server/plugins/$($wasm[0].Name)" }

[unix]
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps

[windows]
doc:
    $env:RUSTDOCFLAGS="-D warnings"; cargo doc --locked --no-deps

validate: lint fmt-check test doc deps-audit build

deps-audit:
    cargo deny check
