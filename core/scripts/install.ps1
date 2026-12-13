# install.ps1 — instala ou remove o binário release do repols
[CmdletBinding()]
param(
    [Alias('q')]
    [switch]$Quiet,
    [Alias('f')]
    [switch]$Force,
    [Alias('h')]
    [switch]$Help,
    [switch]$Uninstall,
    [switch]$Ssh,
    [string]$Log = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Show-Usage {
    @"
Usage: install.ps1 [-Uninstall] [-Quiet] [-Force] [-Log <path>] [-Ssh] [-Help]

Copies the release binary to %LOCALAPPDATA%\repols\bin and adds that folder to the user PATH when it is not already there.
When template.zip sits next to this script, it is extracted to %LOCALAPPDATA%\repols\template. After that, if git can reach the remote and the copy is behind, it is fast-forwarded. Without the zip, git clones https://github.com/eduardoalcantara/repols-template.git there.
--uninstall removes only the binary, the template folder this script created, the manifest, and the PATH entry created by this script.

Options:
  -Uninstall     Undoes the install recorded by this script
  -Quiet, -q     Hides the identification and the progress
  -Force, -f     Allows replacing a foreign file, or uninstalling without asking
  -Log <path>    Copies the output to the given file
  -Ssh           Does not clear the screen and does not ask questions
  -Help, -h      Shows this help

Uninstall with -Quiet or -Ssh requires -Force.
At the uninstall question: 1 = yes, 0 = no, Enter = 0.
"@
}

function Find-ProductRoot {
    $dir = $PSScriptRoot
    while ($true) {
        $cargo = Join-Path $dir 'Cargo.toml'
        if (Test-Path -LiteralPath $cargo -PathType Leaf) {
            $text = Get-Content -LiteralPath $cargo -Raw
            if ($text -match 'name\s*=\s*"repols"') {
                return $dir
            }
        }
        $parent = Split-Path -Parent $dir
        if ([string]::IsNullOrEmpty($parent) -or $parent -eq $dir) {
            return $null
        }
        $dir = $parent
    }
}

function Write-Info {
    param([string]$Message)
    if ($script:LogFile) {
        Add-Content -LiteralPath $script:LogFile -Value $Message -Encoding utf8
    }
    if (-not $Quiet) {
        Write-Host $Message
    }
}

function Write-Fail {
    param([string]$Message)
    if ($script:LogFile) {
        Add-Content -LiteralPath $script:LogFile -Value $Message -Encoding utf8
    }
    [Console]::Error.WriteLine($Message)
}

function Read-Manifest {
    param([string]$Path)
    $data = @{ binary = ''; path_added = '0'; template = '' }
    if (-not (Test-Path -LiteralPath $Path)) {
        return $data
    }
    foreach ($line in Get-Content -LiteralPath $Path) {
        $pair = $line -split '=', 2
        if ($pair.Count -eq 2) {
            $key = $pair[0].Trim().TrimStart([char]0xFEFF)
            $data[$key] = $pair[1].Trim()
        }
    }
    return $data
}

function Write-Manifest {
    param([string]$Path, [string]$Binary, [string]$PathAdded, [string]$Template)
    $dir = Split-Path -Parent $Path
    if (-not (Test-Path -LiteralPath $dir)) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
    }
    $utf8 = New-Object System.Text.UTF8Encoding $false
    [System.IO.File]::WriteAllLines($Path, @("binary=$Binary", "path_added=$PathAdded", "template=$Template"), $utf8)
}

function Get-UserPathEntries {
    $raw = [Environment]::GetEnvironmentVariable('Path', 'User')
    if ([string]::IsNullOrEmpty($raw)) {
        return @()
    }
    return @($raw -split ';' | Where-Object { $_ -ne '' })
}

function Test-PathEntry {
    param([string]$Directory)
    $target = $Directory.TrimEnd('\')
    foreach ($entry in (Get-UserPathEntries)) {
        if ($entry.TrimEnd('\').Equals($target, [StringComparison]::OrdinalIgnoreCase)) {
            return $true
        }
    }
    return $false
}

function Add-UserPathEntry {
    param([string]$Directory)
    $entries = @(Get-UserPathEntries)
    $entries += $Directory
    [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')
}

function Remove-UserPathEntry {
    param([string]$Directory)
    $target = $Directory.TrimEnd('\')
    $entries = @(Get-UserPathEntries | Where-Object {
        -not $_.TrimEnd('\').Equals($target, [StringComparison]::OrdinalIgnoreCase)
    })
    [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')
}

function Read-UninstallAnswer {
    while ($true) {
        Write-Host 'Uninstall the repols installed by this script?'
        Write-Host '1 = yes, 0 = no. Enter = 0.'
        $answer = Read-Host 'Option'
        if ($script:LogFile) {
            Add-Content -LiteralPath $script:LogFile -Value "Option: $answer" -Encoding utf8
        }
        if ([string]::IsNullOrEmpty($answer) -or $answer -eq '0') {
            return $false
        }
        if ($answer -eq '1') {
            return $true
        }
        Write-Host 'Invalid option. Type 1 or 0.'
    }
}

function Update-InstalledTemplate {
    param(
        [string]$Dest,
        [string]$Remote
    )
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
        Write-Info 'SKIP: git was not found, so the template was not checked against the remote'
        return
    }
    if (-not (Test-Path -LiteralPath (Join-Path $Dest '.git') -PathType Container)) {
        Write-Info 'SKIP: the template has no git history, so it was not checked against the remote'
        return
    }
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $native = $null
    if (Test-Path -LiteralPath variable:PSNativeCommandUseErrorActionPreference) {
        $native = $PSNativeCommandUseErrorActionPreference
        $PSNativeCommandUseErrorActionPreference = $false
    }
    try {
        & git -C $Dest remote get-url origin 1>$null 2>$null
        if ($LASTEXITCODE -ne 0) {
            & git -C $Dest remote add origin $Remote 1>$null 2>$null
            if ($LASTEXITCODE -ne 0) {
                Write-Info 'SKIP: the template remote could not be set, so the installed copy stayed'
                return
            }
        }
        $remoteLine = (& git -C $Dest ls-remote origin HEAD 2>$null | Out-String).Trim()
        if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($remoteLine)) {
            Write-Info 'SKIP: the template remote could not be checked, so the installed copy stayed'
            return
        }
        $remoteHead = ($remoteLine -split '\s+', 2)[0]
        $localHead = (& git -C $Dest rev-parse HEAD 2>$null | Out-String).Trim()
        if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($localHead)) {
            Write-Info 'SKIP: the template commit could not be read, so the installed copy stayed'
            return
        }
        if ($localHead -eq $remoteHead) {
            Write-Info 'OK   template matches the remote'
            return
        }
        & git -C $Dest pull --ff-only 1>$null 2>$null
        if ($LASTEXITCODE -ne 0) {
            Write-Info 'SKIP: the template could not be fast-forwarded, so the installed copy stayed'
            return
        }
        $after = (& git -C $Dest rev-parse HEAD 2>$null | Out-String).Trim()
        if ($after -eq $remoteHead) {
            Write-Info 'OK   template updated from the remote'
        }
        elseif ($after -eq $localHead) {
            Write-Info 'OK   template is ahead of the remote; the installed copy stayed'
        }
        else {
            Write-Info 'OK   template updated from the remote'
        }
    }
    finally {
        $ErrorActionPreference = $previous
        if ($null -ne $native) {
            $PSNativeCommandUseErrorActionPreference = $native
        }
    }
}

function Get-TableCliPath {
    param([string]$ProductRoot)
    $command = Get-Command table-cli.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $installed = Join-Path $env:LOCALAPPDATA 'table-cli\bin\table-cli.exe'
    if (Test-Path -LiteralPath $installed) { return $installed }
    $target = Join-Path $ProductRoot 'target'
    if (Test-Path -LiteralPath $target) {
        $found = Get-ChildItem -LiteralPath $target -Recurse -File -Filter table-cli.exe -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTime -Descending |
            Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

function Show-ScriptHeader {
    param([string]$ScriptName, [string]$Purpose, [string]$ProductRoot)
    $exe = Get-TableCliPath $ProductRoot
    if (-not $exe) {
        Write-Fail 'FAIL: table-cli.exe was not found to draw the header'
        exit 1
    }
    $payload = "| Field | Value |`n| --- | --- |`n| Script | $ScriptName |`n| Purpose | $Purpose |"
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $lines = @(& $exe -i $payload --format md --style single --no-color --align left --width auto 2>&1)
    $code = $LASTEXITCODE
    $lines = @($lines | ForEach-Object { [string]$_ })
    $ErrorActionPreference = $previous
    if ($code -ne 0) {
        Write-Fail 'FAIL: table-cli.exe did not draw the header'
        exit 1
    }
    foreach ($line in $lines) { Write-Info $line }
}

if ($Help) {
    Show-Usage
    exit 0
}

$script:LogFile = ''
if ($Log) {
    $parent = Split-Path -Parent $Log
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    Set-Content -LiteralPath $Log -Value '' -Encoding utf8
    $script:LogFile = $Log
}

if (-not $Quiet -and -not $Ssh) {
    Clear-Host
}

$root = Find-ProductRoot
if (-not $root) {
    Write-Fail 'FAIL: product root not found (marker: repols Cargo.toml in /core)'
    exit 1
}

$local = [Environment]::GetFolderPath('LocalApplicationData')
if ([string]::IsNullOrEmpty($local)) {
    Write-Fail 'FAIL: LOCALAPPDATA is not set'
    exit 1
}

$destDir = Join-Path $local 'repols\bin'
$destBin = Join-Path $destDir 'repols.exe'
$manifestPath = Join-Path $local 'repols\install-manifest.txt'
$source = $null
$targetDir = Join-Path $root 'target'
if (Test-Path -LiteralPath $targetDir) {
    $source = Get-ChildItem -LiteralPath $targetDir -Recurse -File |
        Where-Object { $_.Name -in @('repols.exe', 'repols') -and $_.Directory.Name -eq 'release' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}

Show-ScriptHeader 'install.ps1' 'Installs or removes the repols release binary' $root
Write-Info "Product root: $root"
Write-Info "Destino: $destBin"

if ($Uninstall) {
    if (($Quiet -or $Ssh) -and -not $Force) {
        Write-Fail 'FAIL: uninstall with --quiet or --ssh requires --force'
        exit 1
    }
    if (-not $Force -and -not (Read-UninstallAnswer)) {
        Write-Info 'SKIP: uninstall cancelled'
        exit 0
    }
    if (-not (Test-Path -LiteralPath $manifestPath)) {
        Write-Fail 'FAIL: this script has no recorded install'
        exit 1
    }
    $manifest = Read-Manifest $manifestPath
    $installed = [string]$manifest['binary']
    if ($installed -and (Test-Path -LiteralPath $installed)) {
        Remove-Item -LiteralPath $installed -Force
        Write-Info "OK   removed: $installed"
    }
    if ([string]$manifest['path_added'] -eq '1') {
        Remove-UserPathEntry $destDir
        Write-Info "OK   user PATH no longer has: $destDir"
    }
    $installedTemplate = [string]$manifest['template']
    if ($installedTemplate -and (Test-Path -LiteralPath $installedTemplate)) {
        Remove-Item -LiteralPath $installedTemplate -Recurse -Force
        Write-Info "OK   removed: $installedTemplate"
    }
    Remove-Item -LiteralPath $manifestPath -Force
    foreach ($dir in @($destDir, (Split-Path -Parent $destDir))) {
        if ((Test-Path -LiteralPath $dir) -and -not (Get-ChildItem -LiteralPath $dir -Force | Select-Object -First 1)) {
            Remove-Item -LiteralPath $dir -Force
            Write-Info "OK   removed empty folder: $dir"
        }
    }
    Write-Info 'Summary: uninstall finished'
    exit 0
}

if (-not $source -or -not (Test-Path -LiteralPath $source)) {
    Write-Fail 'FAIL: release binary is missing. Run build.ps1.'
    exit 1
}

$foreign = (Test-Path -LiteralPath $destBin) -and -not (Test-Path -LiteralPath $manifestPath)
if ($foreign -and -not $Force) {
    Write-Fail "FAIL: $destBin already exists and was not created by this script. Use --force to replace it."
    exit 1
}

$keptPath = '0'
if (Test-Path -LiteralPath $manifestPath) {
    $previous = Read-Manifest $manifestPath
    if ([string]$previous['path_added'] -eq '1') {
        $keptPath = '1'
    }
}

New-Item -ItemType Directory -Path $destDir -Force | Out-Null
Copy-Item -LiteralPath $source -Destination $destBin -Force
Write-Info "OK   copied: $destBin"

if (Test-PathEntry $destDir) {
    if ($keptPath -ne '1') {
        $keptPath = '0'
    }
    Write-Info "SKIP: user PATH already contains $destDir"
}
else {
    Add-UserPathEntry $destDir
    $keptPath = '1'
    Write-Info "OK   user PATH now includes $destDir"
}

$templateRemote = 'https://github.com/eduardoalcantara/repols-template.git'
$templateDest = Join-Path $local 'repols\template'
$templateZip = Join-Path $PSScriptRoot 'template.zip'
$templateRecorded = ''
$haveZip = Test-Path -LiteralPath $templateZip -PathType Leaf
$haveGit = [bool](Get-Command git -ErrorAction SilentlyContinue)
if ($haveZip -or $haveGit) {
    $owned = $false
    if (Test-Path -LiteralPath $manifestPath) {
        $previousTemplate = Read-Manifest $manifestPath
        if ([string]$previousTemplate['template'] -eq $templateDest) {
            $owned = $true
        }
    }
    if ((Test-Path -LiteralPath $templateDest) -and -not $owned -and -not $Force) {
        Write-Fail "FAIL: $templateDest already exists and was not created by this script. Use --force to replace it."
        exit 1
    }
    if (Test-Path -LiteralPath $templateDest) {
        Remove-Item -LiteralPath $templateDest -Recurse -Force
    }
    if ($haveZip) {
        New-Item -ItemType Directory -Path $templateDest -Force | Out-Null
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [System.IO.Compression.ZipFile]::ExtractToDirectory($templateZip, $templateDest)
        Write-Info "OK   template: $templateDest"
        Update-InstalledTemplate $templateDest $templateRemote
    }
    else {
        New-Item -ItemType Directory -Path (Split-Path -Parent $templateDest) -Force | Out-Null
        & git clone $templateRemote $templateDest
        if ($LASTEXITCODE -ne 0) {
            Write-Fail 'FAIL: git clone of the template remote failed'
            exit 1
        }
        Write-Info "OK   template cloned: $templateDest"
    }
    $templateRecorded = $templateDest
}
else {
    Write-Info 'SKIP: no template.zip and git was not found'
}

Write-Manifest $manifestPath $destBin $keptPath $templateRecorded
Write-Info "OK   manifest: $manifestPath"
Write-Info 'Summary: install finished'
exit 0
