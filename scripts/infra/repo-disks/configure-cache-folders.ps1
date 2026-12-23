# configure-cache-folders.ps1 — aponta o store e o cache do pnpm para R:
[CmdletBinding()]
param(
    [Alias('q')]
    [switch]$Quiet,
    [Alias('f')]
    [switch]$Force,
    [Alias('h')]
    [switch]$Help,
    [switch]$Ssh,
    [switch]$Uninstall,
    [string]$Log = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$script:StoreDest = 'R:\resources\cache\pnpm-store'
$script:CacheDest = 'R:\resources\cache\pnpm-cache'
$script:StateName = 'pnpm-cache-state.json'

function Show-Usage {
    @"
Usage: configure-cache-folders.ps1 [-Quiet] [-Force] [-Uninstall] [-Log <path>] [-Ssh] [-Help]

Points pnpm store and cache to R:\resources\cache. npm and the other tools stay where they are.

Options:
  -Quiet, -q     Does not ask. Changing the cache requires -Force
  -Force, -f     Authorizes the cache change with -Quiet
  -Uninstall     Restores the previous pnpm paths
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

function Test-Interactive {
    if ($Quiet -or $Ssh) { return $false }
    try {
        return [Environment]::UserInteractive -and -not [Console]::IsInputRedirected
    } catch {
        return $false
    }
}

function Read-Confirm {
    param([string]$Prompt)
    while ($true) {
        Write-Host $Prompt
        $answer = Read-Host
        if ([string]::IsNullOrWhiteSpace($answer)) { return $false }
        if ($answer -eq '0') { return $false }
        if ($answer -eq '1') { return $true }
    }
}

function Get-PnpmCommand {
    $command = Get-Command pnpm -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    return $null
}

function Invoke-Pnpm {
    param([string]$Pnpm, [string[]]$PnpmArgs, [string]$WorkDir)
    $previous = Get-Location
    try {
        Set-Location -LiteralPath $WorkDir
        $output = & $Pnpm @PnpmArgs 2>&1
        return [pscustomobject]@{
            Code = $LASTEXITCODE
            Text = (($output | ForEach-Object { [string]$_ }) -join "`n").Trim()
        }
    } finally {
        Set-Location -LiteralPath $previous
    }
}

function Test-EmptyDir {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) { return $true }
    $items = @(Get-ChildItem -LiteralPath $Path -Force -ErrorAction SilentlyContinue)
    return $items.Count -eq 0
}

function Copy-DirContent {
    param([string]$From, [string]$To)
    if (-not (Test-Path -LiteralPath $From)) { return }
    if (-not (Test-EmptyDir $To)) { return }
    New-Item -ItemType Directory -Path $To -Force | Out-Null
    Copy-Item -Path (Join-Path $From '*') -Destination $To -Recurse -Force -ErrorAction SilentlyContinue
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
    Show-ScriptHeader 'configure-cache-folders.ps1' 'Points pnpm store and cache to R:\resources\cache' $root
}

$manifest = Join-Path $PSScriptRoot 'cache-manifest.md'
if (-not (Test-Path -LiteralPath $manifest)) {
    Write-Fail 'FAIL cache-manifest.md was not found.'
    exit 1
}
$manifestText = Get-Content -LiteralPath $manifest -Raw
if ($manifestText -notmatch 'pnpm-store' -or $manifestText -notmatch 'pnpm-cache') {
    Write-Fail 'FAIL cache-manifest.md does not name the pnpm folders.'
    exit 1
}

if (-not (Test-Path -LiteralPath 'R:\')) {
    Write-Fail 'FAIL R: is not available.'
    exit 1
}

$pnpm = Get-PnpmCommand
if (-not $pnpm) {
    Write-Info 'SKIP pnpm not found.'
    exit 0
}

$statePath = Join-Path $PSScriptRoot $script:StateName
$storeNow = Invoke-Pnpm $pnpm @('store', 'path') 'C:\'
$cacheNow = Invoke-Pnpm $pnpm @('config', 'get', 'cache-dir') 'C:\'
Write-Info ("OK pnpm store now {0}" -f $storeNow.Text)
Write-Info ("OK pnpm cache now {0}" -f $cacheNow.Text)

if ($Uninstall) {
    if (-not (Test-Path -LiteralPath $statePath)) {
        Write-Fail 'FAIL previous pnpm paths were not saved.'
        exit 1
    }
    $state = Get-Content -LiteralPath $statePath -Raw | ConvertFrom-Json
    $interactive = Test-Interactive
    if (-not $interactive) {
        if (-not $Force) {
            Write-Fail 'FAIL --quiet requires --force.'
            exit 1
        }
    } else {
        $go = Read-Confirm 'Restore the previous pnpm paths? 0 = no, 1 = yes'
        if (-not $go) {
            Write-Info 'SKIP pnpm paths were not restored.'
            exit 0
        }
    }
    Invoke-Pnpm $pnpm @('config', 'set', 'store-dir', [string]$state.store) 'C:\' | Out-Null
    if ($state.cache) {
        Invoke-Pnpm $pnpm @('config', 'set', 'cache-dir', [string]$state.cache) 'C:\' | Out-Null
    }
    Write-Info ("OK pnpm restored to {0}" -f $state.store)
    exit 0
}

$interactive = Test-Interactive
if (-not $interactive) {
    if (-not $Force) {
        Write-Fail 'FAIL --quiet requires --force.'
        exit 1
    }
} else {
    $go = Read-Confirm 'Point pnpm store and cache to R:\resources\cache? 0 = no, 1 = yes'
    if (-not $go) {
        Write-Info 'SKIP pnpm paths were not changed.'
        exit 0
    }
}

New-Item -ItemType Directory -Path $script:StoreDest -Force | Out-Null
New-Item -ItemType Directory -Path $script:CacheDest -Force | Out-Null
Copy-DirContent $storeNow.Text $script:StoreDest
if ($cacheNow.Text -and $cacheNow.Text -ne 'undefined') {
    Copy-DirContent $cacheNow.Text $script:CacheDest
}

$state = [pscustomobject]@{
    store = $storeNow.Text
    cache = $cacheNow.Text
}
($state | ConvertTo-Json) | Set-Content -LiteralPath $statePath -Encoding utf8

Invoke-Pnpm $pnpm @('config', 'set', 'store-dir', $script:StoreDest) 'C:\' | Out-Null
Invoke-Pnpm $pnpm @('config', 'set', 'cache-dir', $script:CacheDest) 'C:\' | Out-Null

$storeAfter = Invoke-Pnpm $pnpm @('store', 'path') 'C:\'
$cacheAfter = Invoke-Pnpm $pnpm @('config', 'get', 'cache-dir') 'C:\'
if ($storeAfter.Text -ne $script:StoreDest) {
    Write-Fail ("FAIL pnpm: store is {0}" -f $storeAfter.Text)
    exit 1
}
if ($cacheAfter.Text -ne $script:CacheDest) {
    Write-Fail ("FAIL pnpm: cache is {0}" -f $cacheAfter.Text)
    exit 1
}
Write-Info ("OK pnpm -> {0}" -f $script:StoreDest)
Write-Info ("OK pnpm -> {0}" -f $script:CacheDest)
exit 0
