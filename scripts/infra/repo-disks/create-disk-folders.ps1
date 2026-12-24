# create-disk-folders.ps1 — cria a árvore confirmada em R:
[CmdletBinding()]
param(
    [Alias('q')]
    [switch]$Quiet,
    [Alias('f')]
    [switch]$Force,
    [Alias('h')]
    [switch]$Help,
    [switch]$Ssh,
    [string]$Log = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$script:Folders = @(
    'R:\repos\os',
    'R:\repos\software',
    'R:\repos\devices',
    'R:\repos\objects',
    'R:\repos\documents',
    'R:\repos\tre-pa',
    'R:\repos\others',
    'R:\repos\infra-local',
    'R:\resources\active-directory',
    'R:\resources\cache'
)

function Show-Usage {
    @"
Usage: create-disk-folders.ps1 [-Quiet] [-Force] [-Log <path>] [-Ssh] [-Help]

Creates the confirmed folder tree on R:.

Options:
  -Quiet, -q     Does not ask
  -Force, -f     Accepted for the same contract as the other scripts
  -Log <path>    Copies the output to the given file
  -Ssh           Does not clear the screen and does not ask questions
  -Help, -h      Shows this help
"@
}

function Find-RepoRoot {
    $dir = $PSScriptRoot
    while ($true) {
        $spec = Join-Path $dir 'spec-root.md'
        $rules = Join-Path $dir 'rules.md'
        if ((Test-Path -LiteralPath $spec) -and (Test-Path -LiteralPath $rules)) {
            return $dir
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
    Write-Host $Message
}

function Write-Fail {
    param([string]$Message)
    if ($script:LogFile) {
        Add-Content -LiteralPath $script:LogFile -Value $Message -Encoding utf8
    }
    [Console]::Error.WriteLine($Message)
}

function Get-TableCliPath {
    param([string]$RepoRoot)
    $command = Get-Command table-cli.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $installed = Join-Path $env:LOCALAPPDATA 'table-cli\bin\table-cli.exe'
    if (Test-Path -LiteralPath $installed) { return $installed }
    $target = Join-Path $RepoRoot 'core\target'
    if (Test-Path -LiteralPath $target) {
        $found = Get-ChildItem -LiteralPath $target -Recurse -File -Filter table-cli.exe -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTime -Descending |
            Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

function Show-ScriptHeader {
    param([string]$ScriptName, [string]$Purpose, [string]$RepoRoot)
    $exe = Get-TableCliPath $RepoRoot
    if (-not $exe) {
        Write-Fail 'FAIL table-cli.exe was not found to draw the header'
        exit 1
    }
    $payload = "| Campo | Valor |`n| --- | --- |`n| Script | $ScriptName |`n| Função | $Purpose |"
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $lines = @(& $exe -i $payload --format md --style single --no-color --align left --width auto 2>&1)
    $code = $LASTEXITCODE
    $lines = @($lines | ForEach-Object { [string]$_ })
    $ErrorActionPreference = $previous
    if ($code -ne 0) {
        Write-Fail 'FAIL table-cli.exe did not draw the header'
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

$root = Find-RepoRoot
if (-not $root) {
    Write-Fail 'FAIL repository root not found (markers: spec-root.md + rules.md)'
    exit 1
}

if (-not $Quiet) {
    Show-ScriptHeader 'create-disk-folders.ps1' 'Creates the confirmed tree on R:' $root
}

if (-not (Test-Path -LiteralPath 'R:\')) {
    Write-Fail 'FAIL R: is not available.'
    exit 1
}

foreach ($folder in $script:Folders) {
    if (Test-Path -LiteralPath $folder) {
        Write-Info ("SKIP {0}" -f $folder)
        continue
    }
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    Write-Info ("OK Created {0}" -f $folder)
}

Write-Info 'OK folder tree is in place.'
exit 0
