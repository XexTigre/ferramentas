$ErrorActionPreference = 'Stop'

Write-Host 'DesignCraft pt-BR + Codex/MCP' -ForegroundColor Cyan

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Cargo/Rust não encontrado. Instale o Rust 1.95 ou superior e execute este script novamente.'
}

$rust = & rustc --version
Write-Host "Rust: $rust"

$codex = Get-Command codex -ErrorAction SilentlyContinue
if ($codex) {
    Write-Host "Codex encontrado: $($codex.Source)"
} elseif ($env:DESIGNCRAFT_CODEX_BIN -and (Test-Path $env:DESIGNCRAFT_CODEX_BIN)) {
    Write-Host "Codex definido por DESIGNCRAFT_CODEX_BIN: $env:DESIGNCRAFT_CODEX_BIN"
} else {
    Write-Warning 'Codex não foi encontrado agora. A compilação continuará, mas o chat precisará do Codex instalado ou de DESIGNCRAFT_CODEX_BIN.'
}

& cargo build --release -p designcraft -p designcraft-cli
if ($LASTEXITCODE -ne 0) { throw 'Falha no cargo build.' }

$dist = Join-Path $PSScriptRoot 'dist\DesignCraft-PTBR-Codex'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'target\release\designcraft.exe') $dist -Force
Copy-Item (Join-Path $PSScriptRoot 'target\release\designcraft-cli.exe') $dist -Force

Write-Host ''
Write-Host "Build concluído: $dist" -ForegroundColor Green
Write-Host 'Mantenha designcraft.exe e designcraft-cli.exe na mesma pasta.'
