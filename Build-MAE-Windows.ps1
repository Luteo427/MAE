$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo rustc --release --locked --lib --crate-type cdylib
    if ($LASTEXITCODE) { throw 'Runtime build failed' }
    cargo build --release --locked --bin mae
    if ($LASTEXITCODE) { throw 'Studio build failed' }

    $plugin = 'integrations/Unreal/MAE'
    $module = "$plugin/Source/MAE"
    foreach ($path in @('dist', 'integrations/Unity/Runtime/Plugins/x86_64', "$plugin/Binaries/ThirdParty/Win64")) {
        New-Item -ItemType Directory -Force $path | Out-Null
        Copy-Item -LiteralPath 'target/release/mae.dll' -Destination $path
    }
    New-Item -ItemType Directory -Force "$module/ThirdParty" | Out-Null
    Copy-Item -LiteralPath 'target/release/mae.dll.lib' -Destination "$module/ThirdParty"
    Copy-Item -LiteralPath 'sdk/include/mae.h' -Destination "$module/Private"
    Copy-Item -LiteralPath 'target/release/mae.exe' -Destination 'dist/MAE.exe'
} finally {
    Pop-Location
}
