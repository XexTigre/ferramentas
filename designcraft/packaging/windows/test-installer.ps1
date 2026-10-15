param(
    [Parameter(Mandatory)][string]$InstallerPath,
    [Parameter(Mandatory)][string]$PayloadManifestPath,
    [Parameter(Mandatory)][string]$LabPdfPath,
    [Parameter(Mandatory)][string]$LocalAppDataPath
)

$ErrorActionPreference = 'Stop'

function Invoke-CheckedProcess {
    param(
        [Parameter(Mandatory)][string]$Executable,
        [string[]]$Arguments = @(),
        [int]$TimeoutSeconds = 180
    )
    $startInfo = [System.Diagnostics.ProcessStartInfo]::new($Executable)
    foreach ($argument in $Arguments) { [void]$startInfo.ArgumentList.Add($argument) }
    $startInfo.UseShellExecute = $false
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    $process = [System.Diagnostics.Process]::Start($startInfo)
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        $process.Kill()
        throw "Tempo excedido ao executar $Executable."
    }
    [pscustomobject]@{
        ExitCode = $process.ExitCode
        Output = $stdout.GetAwaiter().GetResult() + $stderr.GetAwaiter().GetResult()
    }
}

$installer = (Resolve-Path -LiteralPath $InstallerPath -ErrorAction Stop).ProviderPath
$manifest = Get-Content -LiteralPath $PayloadManifestPath -Raw | ConvertFrom-Json
$pdf = (Resolve-Path -LiteralPath $LabPdfPath -ErrorAction Stop).ProviderPath
$localAppData = [System.IO.Path]::GetFullPath($LocalAppDataPath)
$installRoot = Join-Path $env:RUNNER_TEMP 'DesignCraft teste ç'
$defaultInstallRoot = Join-Path $env:LOCALAPPDATA 'DesignCraft-PTBR-MVP-Candidato'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\DesignCraft-PTBR-MVP-Candidato'
$shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\DesignCraft-PTBR-MVP-Candidato.lnk'
$profileRoot = Join-Path $env:APPDATA 'DesignCraft-PTBR-MVP-Candidato'
$profileSentinel = Join-Path $profileRoot 'validation-sentinel.txt'
$evidenceDir = Join-Path $env:RUNNER_TEMP 'evidencias laboratorio'
$userFile = Join-Path $installRoot 'arquivo-do-usuario.txt'
$missingLabLocalAppData = Join-Path $env:RUNNER_TEMP 'DesignCraft sem Poppler'

if (Test-Path -LiteralPath $installRoot) { throw "A pasta descartável já existe: $installRoot" }
if (Test-Path -LiteralPath $defaultInstallRoot) { throw "A instalação candidata padrão já existe: $defaultInstallRoot" }
if (Test-Path -LiteralPath $uninstallKey) { throw "A entrada de desinstalação do teste já existe: $uninstallKey" }
if (Test-Path -LiteralPath $shortcut) { throw "O atalho do teste já existe: $shortcut" }
if (Test-Path -LiteralPath $profileRoot) { throw "O perfil descartável do teste já existe: $profileRoot" }

# Verify the installer's actual per-user default before testing a custom Unicode path.
$defaultInstall = Invoke-CheckedProcess -Executable $installer -Arguments @('/S')
if ($defaultInstall.ExitCode -ne 0) { throw "A instalação no destino padrão falhou: $($defaultInstall.Output)" }
if (-not (Test-Path -LiteralPath (Join-Path $defaultInstallRoot 'designcraft.exe') -PathType Leaf)) {
    throw "O destino padrão por usuário não recebeu o aplicativo: $defaultInstallRoot"
}
if (-not (Test-Path -LiteralPath $shortcut -PathType Leaf)) { throw 'O atalho do destino padrão não foi criado.' }
$shell = New-Object -ComObject WScript.Shell
try {
    $shortcutTarget = $shell.CreateShortcut($shortcut).TargetPath
} finally {
    [void][Runtime.InteropServices.Marshal]::ReleaseComObject($shell)
}
if ($shortcutTarget -cne (Join-Path $defaultInstallRoot 'Iniciar-DesignCraft.cmd')) {
    throw "O atalho padrão não aponta para o inicializador: $shortcutTarget"
}
$defaultUninstallEntry = Get-ItemProperty -LiteralPath $uninstallKey -ErrorAction Stop
$defaultUninstaller = $defaultUninstallEntry.UninstallString.Trim('"')
$defaultUninstall = Invoke-CheckedProcess -Executable $defaultUninstaller -Arguments @('/S')
if ($defaultUninstall.ExitCode -ne 0) { throw "A remoção da instalação padrão falhou: $($defaultUninstall.Output)" }
if (Test-Path -LiteralPath $defaultInstallRoot) { throw 'A instalação padrão deixou arquivos do aplicativo após a remoção.' }
if (Test-Path -LiteralPath $uninstallKey) { throw 'A instalação padrão deixou a entrada de desinstalação.' }
if (Test-Path -LiteralPath $shortcut) { throw 'A instalação padrão deixou o atalho.' }

$install = Invoke-CheckedProcess -Executable $installer -Arguments @('/S', "/D=$installRoot")
if ($install.ExitCode -ne 0) { throw "O instalador falhou ($($install.ExitCode)): $($install.Output)" }
if (-not (Test-Path -LiteralPath $uninstallKey)) { throw 'A entrada de desinstalação não foi criada.' }
if (-not (Test-Path -LiteralPath $shortcut -PathType Leaf)) { throw 'O atalho do Menu Iniciar não foi criado.' }
$shell = New-Object -ComObject WScript.Shell
try {
    $shortcutTarget = $shell.CreateShortcut($shortcut).TargetPath
} finally {
    [void][Runtime.InteropServices.Marshal]::ReleaseComObject($shell)
}
if ($shortcutTarget -cne (Join-Path $installRoot 'Iniciar-DesignCraft.cmd')) {
    throw "O atalho com caminho Unicode não aponta para o inicializador: $shortcutTarget"
}
$uninstallEntry = Get-ItemProperty -LiteralPath $uninstallKey -ErrorAction Stop
$buildInfo = Get-Content -LiteralPath (Join-Path $installRoot 'BUILD-INFO.txt') -Raw
$versionMatch = [regex]::Match($buildInfo, '(?m)^DesignCraft PT-BR ([0-9]+(?:\.[0-9]+){2})$')
if (-not $versionMatch.Success -or $uninstallEntry.DisplayVersion -ne $versionMatch.Groups[1].Value) {
    throw "Versão do Registro não corresponde a BUILD-INFO.txt: $($uninstallEntry.DisplayVersion)."
}
$profileInfo = [regex]::Match($buildInfo, '(?m)^Profile: (.+)$')
$launcherText = Get-Content -LiteralPath (Join-Path $installRoot 'Iniciar-DesignCraft.cmd') -Raw
if (-not $profileInfo.Success -or $profileInfo.Groups[1].Value -cne '%APPDATA%\DesignCraft-PTBR-MVP-Candidato' -or
    $launcherText -notmatch [regex]::Escape('DESIGNCRAFT_CONFIG_DIR=%APPDATA%\DesignCraft-PTBR-MVP-Candidato') -or
    $launcherText -notmatch [regex]::Escape('DESIGNCRAFT_PROPOSALS=1')) {
    throw 'O inicializador e BUILD-INFO.txt não apontam para o perfil candidato isolado com propostas revisáveis.'
}
$uninstaller = Join-Path $installRoot 'Desinstalar.exe'
$expectedUninstallString = '"' + $uninstaller + '"'
if ($uninstallEntry.UninstallString -cne $expectedUninstallString) {
    throw "UninstallString inválida no Registro: '$($uninstallEntry.UninstallString)' (esperada '$expectedUninstallString')."
}

foreach ($file in $manifest.files) {
    $relative = ([string]$file.destination).Replace('/', '\')
    $installed = Join-Path $installRoot $relative
    if (-not (Test-Path -LiteralPath $installed -PathType Leaf)) {
        throw "Arquivo do manifesto ausente após a instalação: $installed"
    }
}
foreach ($relativeDirectory in @('assets\app-icon', 'assets\fonts', 'docs\brand')) {
    $directory = Join-Path $installRoot $relativeDirectory
    if (-not (Test-Path -LiteralPath $directory -PathType Container)) {
        throw "Diretório esperado ausente: $directory"
    }
}
foreach ($flattened in @('LICENSE.txt', 'LICENSE-brand.txt', 'OFL-Inter.txt')) {
    if (Test-Path -LiteralPath (Join-Path $installRoot $flattened)) {
        throw "Arquivo interno extraído na raiz em vez da pasta do manifesto: $flattened"
    }
}

$checksumFile = Join-Path $installRoot 'SHA256SUMS.txt'
foreach ($line in Get-Content -LiteralPath $checksumFile) {
    if ($line -notmatch '^([a-f0-9]{64})\s{2}(.+)$') { throw "Linha de hash inválida: $line" }
    $expected = $Matches[1]
    $relative = $Matches[2].Replace('/', '\')
    $path = Join-Path $installRoot $relative
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Arquivo listado no checksum ausente: $relative" }
    $actual = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { throw "Checksum não confere: $relative" }
}

$smokePdf = Join-Path $env:RUNNER_TEMP 'DesignCraft instalado.pdf'
$cli = Join-Path $installRoot 'designcraft-cli.exe'
$cliResult = Invoke-CheckedProcess -Executable $cli -Arguments @('run', '--sample', '--export', $smokePdf) -TimeoutSeconds 180
if ($cliResult.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $smokePdf -PathType Leaf)) {
    throw "A CLI instalada falhou: $($cliResult.Output)"
}
if ((Get-Item -LiteralPath $smokePdf).Length -lt 100) { throw 'A CLI instalada exportou um PDF vazio.' }

if (Test-Path -LiteralPath $evidenceDir) { Remove-Item -LiteralPath $evidenceDir -Recurse -Force }
$oldLocalAppData = $env:LOCALAPPDATA
$env:LOCALAPPDATA = $localAppData
try {
    $lab = Join-Path $installRoot 'Executar-Laboratorio.cmd'
    & $lab 'prepare' $pdf $evidenceDir
    $labExitCode = $LASTEXITCODE
    if ($labExitCode -ne 0) { throw "A captura Poppler do PDF conhecido falhou (código $labExitCode)." }
    $capturedViews = @(Get-ChildItem -LiteralPath $evidenceDir -Filter '*.png' -File -Recurse)
    if ($capturedViews.Count -lt 5) { throw "O laboratório não produziu as vistas esperadas: $($capturedViews.Count)." }

    $env:LOCALAPPDATA = $missingLabLocalAppData
    $missingLabOutput = (& $lab 'prepare' $pdf (Join-Path $env:RUNNER_TEMP 'sem-poppler-saida') 2>&1 | Out-String)
    $missingLabExitCode = $LASTEXITCODE
    if ($missingLabExitCode -eq 0 -or $missingLabOutput -notmatch '(?i)ferramentas PDF nao encontradas|poppler') {
        throw "O laboratório não explicou claramente a dependência Poppler ausente: $missingLabOutput"
    }
    $env:LOCALAPPDATA = $localAppData

    $invalidPdf = Join-Path $env:RUNNER_TEMP 'pdf invalido.txt'
    Set-Content -LiteralPath $invalidPdf -Value 'isto nao e um PDF'
    $invalidOutput = Join-Path $env:RUNNER_TEMP 'evidencias-invalidas'
    $invalidResult = (& $lab 'prepare' $invalidPdf $invalidOutput 2>&1 | Out-String)
    if ($LASTEXITCODE -eq 0 -or $invalidResult -notmatch '(?i)not a PDF|arquivo.*não.*PDF|arquivo.*nao.*PDF') {
        throw "O laboratório não recusou o arquivo inválido com uma mensagem clara: $invalidResult"
    }
} finally {
    if ($null -eq $oldLocalAppData) {
        Remove-Item Env:LOCALAPPDATA -ErrorAction SilentlyContinue
    } else {
        $env:LOCALAPPDATA = $oldLocalAppData
    }
}

Set-Content -LiteralPath $userFile -Value 'arquivo criado pelo usuário'
$null = New-Item -ItemType Directory -Path $profileRoot
Set-Content -LiteralPath $profileSentinel -Value 'perfil de usuário preservado'
$reinstall = Invoke-CheckedProcess -Executable $installer -Arguments @('/S', "/D=$installRoot")
if ($reinstall.ExitCode -ne 0) { throw "A reinstalação falhou: $($reinstall.Output)" }
if (-not (Test-Path -LiteralPath $userFile -PathType Leaf)) { throw 'A reinstalação apagou um arquivo do usuário.' }
if (-not (Test-Path -LiteralPath $profileSentinel -PathType Leaf)) { throw 'A reinstalação apagou o perfil separado do usuário.' }
$registeredUninstaller = $uninstallEntry.UninstallString.Trim('"')
$uninstall = Invoke-CheckedProcess -Executable $registeredUninstaller -Arguments @('/S')
if ($uninstall.ExitCode -ne 0) { throw "A desinstalação falhou: $($uninstall.Output)" }
if (-not (Test-Path -LiteralPath $userFile -PathType Leaf)) { throw 'A desinstalação apagou um arquivo do usuário.' }
if (-not (Test-Path -LiteralPath $profileSentinel -PathType Leaf)) { throw 'A desinstalação apagou o perfil separado do usuário.' }
if (Test-Path -LiteralPath (Join-Path $installRoot 'designcraft.exe')) { throw 'O executável permaneceu após a desinstalação.' }
if (Test-Path -LiteralPath $uninstallKey) { throw 'A entrada de desinstalação permaneceu no Registro.' }
if (Test-Path -LiteralPath $shortcut) { throw 'O atalho permaneceu após a desinstalação.' }

Remove-Item -LiteralPath $userFile -Force
Remove-Item -LiteralPath $installRoot -Force
Remove-Item -LiteralPath $profileSentinel -Force
Remove-Item -LiteralPath $profileRoot -Force
Write-Host 'Aprovação: destino padrão por usuário, caminho Unicode, reinstalação, manifesto, perfil separado, CLI, Poppler, checksum, atalho, Registro, desinstalação registrada e preservação dos arquivos do usuário.'
