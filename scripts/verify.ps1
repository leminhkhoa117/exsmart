# Gate duy nhat cho rewrite Rust (Strategy muc 5): thuc hien tu re den dat de fail nhanh.
# May dev khong co MSVC lien ket nen cargo chay trong container rust:1-slim (D6).
param([switch]$SkipClient)
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

function Invoke-Cargo([string]$CargoArgs, [string[]]$DockerExtra = @()) {
    Write-Host "== cargo $CargoArgs" -ForegroundColor Cyan
    $dockerArgs = @(
        'run', '--rm',
        '-v', "${Root}:/repo",
        '-v', 'ptbrain-cargo-registry:/usr/local/cargo/registry',
        '-v', 'ptbrain-cargo-target:/repo/server/target',
        '-w', '/repo/server', 'rust:1-slim',
        'sh', '-c', "rustup component add clippy rustfmt >/dev/null 2>&1; $CargoArgs"
    )
    & docker @dockerArgs @DockerExtra
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $CargoArgs" }
}

Invoke-Cargo "cargo fmt --check"
Invoke-Cargo "cargo clippy --all-targets -- -D warnings"
Write-Host "== dung Mongo test (docker compose)" -ForegroundColor Cyan
docker compose up -d mongo-test | Out-Null
docker compose up mongo-test-init | Out-Null
Invoke-Cargo "cargo test" -DockerExtra @('--network', 'pt-brain_default', '-e', 'TEST_MONGO_URI=mongodb://mongo-test:27017/pt-brain-test?replicaSet=rs0')

Write-Host "== codegen freshness (xtask)" -ForegroundColor Cyan
Invoke-Cargo "cargo run --quiet -p xtask"
$dirty = git status --porcelain -- contract client/src/api/generated
if ($dirty) {
    Write-Host $dirty
    throw "File sinh tu dong bi cu (contract/ hoac client/src/api/generated). Hay commit phan vua sinh lai."
}

Write-Host "== module boundary / file size check" -ForegroundColor Cyan
node scripts/check-bounds.mjs
if ($LASTEXITCODE -ne 0) { throw "check-bounds failed" }

if (-not $SkipClient) {
    Write-Host "== client lint + glass test + build" -ForegroundColor Cyan
    npm run lint
    if ($LASTEXITCODE -ne 0) { throw "lint failed" }
    npm run test:glass
    if ($LASTEXITCODE -ne 0) { throw "test:glass failed" }
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "client build failed" }
}

Write-Host "VERIFY OK" -ForegroundColor Green
