$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    & cargo build --locked --release -p designcraft -p designcraft-cli -p designcraft-review-lab
    if ($LASTEXITCODE -ne 0) { throw 'Falha no cargo build.' }

    $metadataJson = & cargo metadata --locked --format-version 1 --no-deps
    if ($LASTEXITCODE -ne 0) { throw 'Falha no cargo metadata.' }
    $metadata = $metadataJson | ConvertFrom-Json
    $releaseDir = Join-Path $metadata.target_directory 'release'
    $distRoot = Join-Path $PSScriptRoot 'dist'
    $dist = Join-Path $distRoot 'DesignCraft-PTBR-Codex'
    $manifestPath = Join-Path $PSScriptRoot 'packaging/windows/payload.json'
    $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if ($manifest.schemaVersion -ne 1 -or -not $manifest.files) {
        throw "Manifesto de pacote inválido: $manifestPath"
    }

    $preparedFiles = @()
    $destinations = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($entry in $manifest.files) {
        $destination = [string]$entry.destination
        $normalizedDestination = $destination.Replace('/', '\')
        if ([System.IO.Path]::IsPathRooted($normalizedDestination) -or
            $normalizedDestination.Split('\') -contains '..' -or
            $normalizedDestination.Split('\') -contains '.') {
            throw "Destino inválido no manifesto: $destination"
        }
        if (-not $destinations.Add($normalizedDestination)) {
            throw "Destino repetido no manifesto: $destination"
        }

        $source = [string]$entry.source
        if ($source -eq 'generated:build-info' -or $source -eq 'generated:checksums') {
            $preparedFiles += [pscustomobject]@{ Source = $source; Destination = $normalizedDestination }
            continue
        }
        if ($source.StartsWith('release:', [System.StringComparison]::Ordinal)) {
            $relativeSource = $source.Substring('release:'.Length).Replace('/', '\')
            $sourcePath = Join-Path $releaseDir $relativeSource
        } elseif ($source.StartsWith('repo:', [System.StringComparison]::Ordinal)) {
            $relativeSource = $source.Substring('repo:'.Length).Replace('/', '\')
            $sourcePath = Join-Path $PSScriptRoot $relativeSource
        } else {
            throw "Origem inválida no manifesto: $source"
        }
        $resolvedSource = Resolve-Path -LiteralPath $sourcePath -ErrorAction Stop
        if (-not (Test-Path -LiteralPath $resolvedSource.ProviderPath -PathType Leaf)) {
            throw "Arquivo obrigatório ausente: $sourcePath"
        }
        $preparedFiles += [pscustomobject]@{
            Source = $resolvedSource.ProviderPath
            Destination = $normalizedDestination
        }
    }

    $buildInfoEntry = @($preparedFiles | Where-Object Source -eq 'generated:build-info')
    $checksumsEntry = @($preparedFiles | Where-Object Source -eq 'generated:checksums')
    if ($buildInfoEntry.Count -ne 1 -or $checksumsEntry.Count -ne 1) {
        throw 'O manifesto precisa conter BUILD-INFO e SHA256SUMS exatamente uma vez.'
    }
    $buildInfoPath = Join-Path $dist $buildInfoEntry[0].Destination
    $checksumsPath = Join-Path $dist $checksumsEntry[0].Destination
    $payloadNshPath = Join-Path $distRoot 'DesignCraft-PTBR-Codex-Payload.nsh'

    $versionMatch = [regex]::Match(
        (Get-Content -LiteralPath (Join-Path $PSScriptRoot 'Cargo.toml') -Raw),
        '(?m)^\[workspace\.package\]\s*[\s\S]*?^version\s*=\s*"([^"]+)"'
    )
    if (-not $versionMatch.Success) { throw 'Não foi possível obter a versão do workspace Cargo.toml.' }
    $commit = $env:GITHUB_SHA
    if (-not $commit) {
        $commit = (& git -C $PSScriptRoot rev-parse HEAD).Trim()
        if ($LASTEXITCODE -ne 0) { throw 'Não foi possível identificar o commit de compilação.' }
    }

    $expectedDist = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot 'dist/DesignCraft-PTBR-Codex'))
    if ([System.IO.Path]::GetFullPath($dist) -ne $expectedDist) { throw 'Caminho de saída inesperado.' }
    if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $dist | Out-Null

    $buildLines = @(
        "DesignCraft PT-BR $($versionMatch.Groups[1].Value)",
        "Commit: $commit",
        'Architecture: Windows x64',
        'Profile: %APPDATA%\DesignCraft-PTBR-MVP-Candidato'
    )
    [System.IO.File]::WriteAllLines($buildInfoPath, $buildLines, [System.Text.UTF8Encoding]::new($false))

    foreach ($file in $preparedFiles) {
        if ($file.Source -like 'generated:*') { continue }
        $destinationPath = Join-Path $dist $file.Destination
        $parent = Split-Path -Parent $destinationPath
        New-Item -ItemType Directory -Force -Path $parent | Out-Null
        Copy-Item -LiteralPath $file.Source -Destination $destinationPath -Force
    }

    $checksumLines = foreach ($file in $preparedFiles | Where-Object Source -ne 'generated:checksums') {
        $destinationPath = Join-Path $dist $file.Destination
        if (-not (Test-Path -LiteralPath $destinationPath -PathType Leaf)) {
            throw "Arquivo do pacote não foi produzido: $destinationPath"
        }
        $hash = (Get-FileHash -LiteralPath $destinationPath -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $($file.Destination.Replace('\', '/'))"
    }
    [System.IO.File]::WriteAllLines(
        $checksumsPath,
        [string[]]$checksumLines,
        [System.Text.UTF8Encoding]::new($false)
    )

    $installLines = [System.Collections.Generic.List[string]]::new()
    $installLines.Add('!macro InstallPayload')
    $lastOutputDir = $null
    foreach ($file in $preparedFiles) {
        $parent = Split-Path -Parent $file.Destination
        $outPath = if ($parent) { '$INSTDIR\' + $parent } else { '$INSTDIR' }
        if ($outPath -ne $lastOutputDir) {
            $installLines.Add(('  SetOutPath "{0}"' -f $outPath))
            $lastOutputDir = $outPath
        }
        $installLines.Add(('  File "${INPUT_DIR}\{0}"' -f $file.Destination))
    }
    $installLines.Add('!macroend')
    $installLines.Add('!macro UninstallPayload')
    foreach ($file in $preparedFiles) {
        $installLines.Add(('  Delete "$INSTDIR\{0}"' -f $file.Destination))
    }
    $directories = $preparedFiles |
        ForEach-Object { Split-Path -Parent $_.Destination } |
        Where-Object { $_ } |
        Sort-Object { $_.Length } -Descending -Unique
    foreach ($directory in $directories) {
        $installLines.Add(('  RMDir "$INSTDIR\{0}"' -f $directory))
    }
    $installLines.Add('!macroend')
    [System.IO.File]::WriteAllLines(
        $payloadNshPath,
        $installLines,
        [System.Text.UTF8Encoding]::new($false)
    )

    Write-Host "Build concluído: $dist"
    Write-Host "Manifesto NSIS: $payloadNshPath"
    Write-Host "Commit: $commit"
} finally {
    Pop-Location
}
