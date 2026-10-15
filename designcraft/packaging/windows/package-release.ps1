$ErrorActionPreference = 'Stop'
$designcraftRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$distRoot = Join-Path $designcraftRoot 'dist'
$portable = Join-Path $distRoot 'DesignCraft-PTBR-Codex'
$archive = Join-Path $distRoot 'DesignCraft-PTBR-Codex.zip'
$installer = Join-Path $distRoot 'DesignCraft-PTBR-MVP-Setup.exe'

if (-not (Test-Path -LiteralPath (Join-Path $portable 'BUILD-INFO.txt') -PathType Leaf)) {
    throw "Informações da compilação ausentes em $portable"
}
if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) {
    throw "Instalador ausente em $installer"
}
if (Test-Path -LiteralPath (Join-Path $portable 'DesignCraft-PTBR-MVP-Setup.exe')) {
    throw 'O instalador não pode entrar no arquivo portátil.'
}
if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive -Force }
Compress-Archive -Path (Join-Path $portable '*') -DestinationPath $archive -CompressionLevel Optimal

$installerHash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant()
"$installerHash  DesignCraft-PTBR-MVP-Setup.exe" |
    Set-Content -LiteralPath "$installer.sha256" -Encoding ascii
$archiveHash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
"$archiveHash  DesignCraft-PTBR-Codex.zip" |
    Set-Content -LiteralPath "$archive.sha256" -Encoding ascii
Write-Host "Pacote portátil: $archive ($archiveHash)"
Write-Host "Instalador: $installer ($installerHash)"
