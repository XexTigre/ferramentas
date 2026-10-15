$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    & cargo build --locked --release -p designcraft -p designcraft-cli -p designcraft-review-lab
    if ($LASTEXITCODE -ne 0) { throw 'Falha no cargo build.' }
    $metadataJson = & cargo metadata --locked --format-version 1 --no-deps
    if ($LASTEXITCODE -ne 0) { throw 'Falha no cargo metadata.' }
    $metadata = $metadataJson | ConvertFrom-Json
    $dist = Join-Path $PSScriptRoot 'dist/DesignCraft-PTBR-Codex'
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    foreach ($name in @('designcraft.exe', 'designcraft-cli.exe', 'designcraft-review-lab.exe')) {
        Copy-Item (Join-Path $metadata.target_directory "release/$name") $dist -Force
    }
    foreach ($name in @('Iniciar-DesignCraft.cmd', 'LEIA-ME.txt')) {
        Copy-Item (Join-Path $PSScriptRoot "packaging/windows/$name") $dist -Force
    }
    Copy-Item (Join-Path $PSScriptRoot 'LICENSE-MIT') $dist -Force
    Copy-Item (Join-Path $PSScriptRoot 'LICENSE-APACHE') $dist -Force
    Get-ChildItem $dist -Filter '*.exe' | Get-FileHash -Algorithm SHA256 |
        ForEach-Object { "$($_.Hash.ToLower())  $(Split-Path $_.Path -Leaf)" } |
        Set-Content (Join-Path $dist 'SHA256SUMS.txt')
    Write-Host "Build concluído: $dist"
} finally {
    Pop-Location
}
