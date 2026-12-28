$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot/.."
try {
    cargo build --locked --release --target wasm32-unknown-unknown
    if ($LASTEXITCODE) {throw "Wasm compilation failed"}
    Copy-Item target/wasm32-unknown-unknown/release/rf8.wasm package/component.wasm
} finally { Pop-Location }
