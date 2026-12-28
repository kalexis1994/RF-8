$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location "$PSScriptRoot/.."
try {
    cargo build --locked --release --target wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw "Audio component compilation failed" }
    cargo build --locked --release --manifest-path plugin-ui/Cargo.toml --target-dir target --target wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw "Control panel compilation failed" }
    $release = "target/wasm32-unknown-unknown/release"
    wasm-bindgen "$release/rf8_panel.wasm" --target web --out-dir package/web --out-name app --no-typescript
    if ($LASTEXITCODE) { throw "Panel generation failed" }
    Copy-Item "$release/rf8.wasm" package/component.wasm
} finally { Pop-Location }
