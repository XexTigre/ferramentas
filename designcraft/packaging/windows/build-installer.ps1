param(
    [Parameter(Mandatory)][string]$PortableDirectory
)

$ErrorActionPreference = 'Stop'
$designcraftRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$expectedPortable = [System.IO.Path]::GetFullPath((Join-Path $designcraftRoot 'dist/DesignCraft-PTBR-Codex'))
$inputDir = [System.IO.Path]::GetFullPath((Resolve-Path -LiteralPath $PortableDirectory -ErrorAction Stop).ProviderPath)
if ($inputDir -ne $expectedPortable) {
    throw "A pasta do pacote portátil deve ser $expectedPortable (recebido: $inputDir)"
}

$manifestPath = Join-Path $PSScriptRoot 'payload.json'
$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
foreach ($entry in $manifest.files) {
    $relative = ([string]$entry.destination).Replace('/', '\')
    $path = Join-Path $inputDir $relative
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Arquivo obrigatório ausente antes do NSIS: $path"
    }
}

$nsis = Join-Path ([System.Environment]::GetFolderPath('ProgramFilesX86')) 'NSIS/makensis.exe'
if (-not (Test-Path -LiteralPath $nsis -PathType Leaf)) {
    choco upgrade nsis --yes --no-progress
    if ($LASTEXITCODE -ne 0) { throw 'Falha ao instalar o NSIS no executor Windows.' }
}
if (-not (Test-Path -LiteralPath $nsis -PathType Leaf)) { throw "Compilador NSIS ausente: $nsis" }

$distRoot = Split-Path -Parent $inputDir
$installer = Join-Path $distRoot 'DesignCraft-PTBR-MVP-Setup.exe'
if (Test-Path -LiteralPath $installer) { Remove-Item -LiteralPath $installer -Force }
$temporaryRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [System.IO.Path]::GetTempPath() }
$outputFile = Join-Path $temporaryRoot ('DesignCraft-PTBR-MVP-Setup-' + [guid]::NewGuid().ToString('N') + '.exe')
$payloadInclude = Join-Path $distRoot 'DesignCraft-PTBR-Codex-Payload.nsh'
if (-not (Test-Path -LiteralPath $payloadInclude -PathType Leaf)) {
    throw "O include NSIS gerado pelo manifesto não existe: $payloadInclude"
}
$buildInfo = Get-Content -LiteralPath (Join-Path $inputDir 'BUILD-INFO.txt') -Raw
$versionMatch = [regex]::Match($buildInfo, '(?m)^DesignCraft PT-BR ([0-9]+(?:\.[0-9]+){2})$')
if (-not $versionMatch.Success) { throw 'BUILD-INFO.txt não contém uma versão válida.' }

$inputDirForNsis = $inputDir.Replace('"', '\"')
$outputFileForNsis = $outputFile.Replace('"', '\"')
$payloadForNsis = $payloadInclude.Replace('"', '\"')
try {
    & $nsis "/DINPUT_DIR=$inputDirForNsis" "/DOUTPUT_FILE=$outputFileForNsis" "/DPAYLOAD_INCLUDE=$payloadForNsis" "/DAPP_VERSION=$($versionMatch.Groups[1].Value)" (Join-Path $PSScriptRoot 'mvp-installer.nsi')
    if ($LASTEXITCODE -ne 0) { throw "NSIS falhou ao compilar $installer" }
    if (-not (Test-Path -LiteralPath $outputFile -PathType Leaf)) { throw "NSIS não produziu o instalador: $outputFile" }
    if ((Get-Item -LiteralPath $outputFile).Length -le 0) { throw 'NSIS produziu um instalador vazio.' }
    Move-Item -LiteralPath $outputFile -Destination $installer
} finally {
    if (Test-Path -LiteralPath $outputFile) { Remove-Item -LiteralPath $outputFile -Force }
}
Write-Host "Instalador criado: $installer"
Write-Host "Bytes: $((Get-Item -LiteralPath $installer).Length)"
