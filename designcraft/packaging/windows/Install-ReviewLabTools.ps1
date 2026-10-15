param(
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA 'DesignCraft-PTBR-MVP-Tools\poppler-26.09.0'),
    [string]$ArchivePath
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$releaseUrl = 'https://github.com/oschwartz10612/poppler-windows/releases/download/v26.09.0-0/Release-26.09.0-0.zip'
$expectedSha256 = '7a6f256a0ddf7536182246a5733331bf4677cbcc34f4663774947ad34556c8d0'
$expectedVersion = '26.09.0'
$toolNames = @('pdfinfo.exe', 'pdftotext.exe', 'pdftoppm.exe')

function Test-PopplerInstall {
    param([Parameter(Mandatory)][string]$Root)

    $bin = Join-Path $Root 'Library\bin'
    foreach ($name in $toolNames) {
        $exe = Join-Path $bin $name
        if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
            throw "Ferramenta Poppler ausente na instalação existente: $exe"
        }
        $startInfo = [System.Diagnostics.ProcessStartInfo]::new($exe)
        $startInfo.Arguments = '-v'
        $startInfo.UseShellExecute = $false
        $startInfo.RedirectStandardOutput = $true
        $startInfo.RedirectStandardError = $true
        $process = [System.Diagnostics.Process]::Start($startInfo)
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(30000)) {
            $process.Kill()
            throw "Tempo excedido ao identificar $name."
        }
        $versionText = $stdout.GetAwaiter().GetResult() + $stderr.GetAwaiter().GetResult()
        if ($process.ExitCode -ne 0 -or $versionText -notmatch [regex]::Escape($expectedVersion)) {
            throw "Versão inesperada em $name (esperada $expectedVersion): $versionText"
        }
    }
    foreach ($license in @('share\poppler\COPYING', 'share\poppler\COPYING.gpl2')) {
        if (-not (Test-Path -LiteralPath (Join-Path $Root $license) -PathType Leaf)) {
            throw "Licença Poppler ausente: $license"
        }
    }
}

$resolvedRoot = [System.IO.Path]::GetFullPath($InstallRoot)
if (Test-Path -LiteralPath $resolvedRoot) {
    Test-PopplerInstall -Root $resolvedRoot
    Write-Host "Poppler $expectedVersion já está instalado em $resolvedRoot"
    return
}

$parent = Split-Path -Parent $resolvedRoot
New-Item -ItemType Directory -Force -Path $parent | Out-Null
$stageRoot = Join-Path $parent ('.poppler-stage-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stageRoot | Out-Null
$downloadedArchive = -not $ArchivePath
try {
    if ($downloadedArchive) {
        $ArchivePath = Join-Path $stageRoot 'poppler.zip'
        Invoke-WebRequest -Uri $releaseUrl -OutFile $ArchivePath -UseBasicParsing
    }
    $resolvedArchive = Resolve-Path -LiteralPath $ArchivePath -ErrorAction Stop
    $actualSha256 = (Get-FileHash -LiteralPath $resolvedArchive.ProviderPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualSha256 -ne $expectedSha256) {
        throw "Hash SHA-256 inesperado para o pacote Poppler: $actualSha256"
    }

    $extractRoot = Join-Path $stageRoot 'extraido'
    Expand-Archive -LiteralPath $resolvedArchive.ProviderPath -DestinationPath $extractRoot
    $extractedRoot = Join-Path $extractRoot 'poppler-26.09.0'
    if (-not (Test-Path -LiteralPath $extractedRoot -PathType Container)) {
        throw 'O pacote verificado não contém a pasta poppler-26.09.0 esperada.'
    }
    Test-PopplerInstall -Root $extractedRoot
    Move-Item -LiteralPath $extractedRoot -Destination $resolvedRoot
    Test-PopplerInstall -Root $resolvedRoot
    Write-Host "Poppler $expectedVersion instalado em $resolvedRoot"
    Write-Host "SHA-256 do pacote: $actualSha256"
} finally {
    if (Test-Path -LiteralPath $stageRoot) {
        Remove-Item -LiteralPath $stageRoot -Recurse -Force
    }
}
