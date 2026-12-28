# Boots the pinned server in an isolated directory and checks the real host loads
# the release plugin, registers its handlers, and makes every layer world available.
# Requires a release WASM built with `just build`.

$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "../..")
$Manifest = Join-Path $Root "tools/integration/server.toml"
$Work = Join-Path $Root "target/integration"
$Logs = Join-Path $Work "logs"
$PluginName = "mine_in_abyss"

function Manifest-Value($Key) {
    $line = Select-String -Path $Manifest -Pattern "^$Key" | Select-Object -First 1
    return ($line.Line -replace '^[^=]*=\s*"?([^"]*)"?.*', '$1')
}

$Tag = Manifest-Value "tag"
$Timeout = [int](Manifest-Value "startup_timeout_secs")
$Asset = "pumpkin-X64-Windows.exe"
$Wasm = Join-Path $Root "target/wasm32-wasip3/release/$PluginName.wasm"
if (-not (Test-Path $Wasm)) {
    throw "Release WASM not found at $Wasm. Run 'just build' first."
}

if (Test-Path $Work) { Remove-Item -Recurse -Force $Work }
New-Item -ItemType Directory -Force -Path (Join-Path $Work "server/plugins"), $Logs | Out-Null

$EncodedTag = $Tag -replace '\+', '%2B'
$BaseUrl = "https://github.com/Pumpkin-MC/Pumpkin/releases/download/$EncodedTag"
$Cache = Join-Path $Root "target/integration-cache/$Tag"
$CachedBin = Join-Path $Cache $Asset
$ServerBin = Join-Path $Work "server/pumpkin.exe"

if (Test-Path $CachedBin) {
    Write-Host "Using cached Pumpkin $Tag ($Asset)..."
} else {
    Write-Host "Downloading Pumpkin $Tag ($Asset)..."
    New-Item -ItemType Directory -Force -Path $Cache | Out-Null
    $ProgressPreference = "SilentlyContinue"
    Invoke-WebRequest -Uri "$BaseUrl/$Asset" -OutFile "$CachedBin.tmp"
    Move-Item "$CachedBin.tmp" $CachedBin
}
Copy-Item $CachedBin $ServerBin
Copy-Item $Wasm (Join-Path $Work "server/plugins/$PluginName.wasm")

# This server owns only its isolated test directory; no local layer worlds are used.
$LogFile = Join-Path $Logs "server.log"
Write-Host "Starting server (timeout ${Timeout}s)..."
$proc = Start-Process -FilePath $ServerBin -WorkingDirectory (Join-Path $Work "server") `
    -RedirectStandardOutput $LogFile -RedirectStandardError (Join-Path $Logs "server.err") `
    -PassThru -NoNewWindow

$loaded = $false
for ($i = 0; $i -lt $Timeout; $i++) {
    if ((Test-Path $LogFile) -and (Select-String -Path $LogFile -Pattern "Mine In Abyss loaded" -Quiet)) {
        $loaded = $true
        break
    }
    if ($proc.HasExited) { break }
    Start-Sleep -Seconds 1
}

if (-not $proc.HasExited) { $proc.Kill() }

function Fail($Msg) {
    Write-Host "FAIL: $Msg" -ForegroundColor Red
    Write-Host "Server log retained at $LogFile"
    if (Test-Path $LogFile) { Get-Content $LogFile -Tail 40 }
    exit 1
}

if (-not $loaded) { Fail "plugin did not report a successful load" }
if (-not (Select-String -Path $LogFile -Pattern "Worlds: 8 layer world\(s\) available" -Quiet)) {
    Fail "not all layer worlds were created"
}
if (-not (Select-String -Path $LogFile -Pattern "Registered 11 event\(s\)" -Quiet)) {
    Fail "event handlers were not registered"
}
if (-not (Select-String -Path $LogFile -Pattern "Registered 1 command\(s\)" -Quiet)) {
    Fail "command handler was not registered"
}
if (Select-String -Path $LogFile -Pattern "panic|plugin error|failed to load plugin" -Quiet) {
    Fail "server log contains a panic or plugin load error"
}

Write-Host "PASS: plugin loaded, eight layer worlds created, handlers registered, no load errors." -ForegroundColor Green
Write-Host "Logs: $LogFile"
