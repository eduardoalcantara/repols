# package.ps1 — monta o pacote do repols com o template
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

function Show-Usage {
    @"
Usage: package.ps1 [-Quiet] [-Force] [-Log <path>] [-Ssh] [-Help]

Builds core/dist/repols-<version>-windows-x64.zip with the release binary, template.zip and install.ps1.
template.zip includes the template .git. A dirty template tree fails unless -Force.

Options:
  -Quiet, -q     Hides the identification and the progress
  -Force, -f     Allows a dirty template tree and replaces an existing package
  -Log <path>    Copies the output to the given file
  -Ssh           Does not clear the screen and does not ask questions
  -Help, -h      Shows this help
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

function Get-PackageVersion {
    param([string]$ProductRoot)
    $text = Get-Content -LiteralPath (Join-Path $ProductRoot 'Cargo.toml') -Raw
    if ($text -match 'version\s*=\s*"([^"]+)"') {
        return $Matches[1]
    }
    return $null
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

Show-ScriptHeader 'package.ps1' 'Packs the repols binary and the template' $root
Write-Info "Product root: $root"

$version = Get-PackageVersion $root
if (-not $version) {
    Write-Fail 'FAIL: package version was not found in Cargo.toml'
    exit 1
}

$binary = $null
$targetDir = Join-Path $root 'target'
if (Test-Path -LiteralPath $targetDir) {
    $binary = Get-ChildItem -LiteralPath $targetDir -Recurse -File |
        Where-Object { $_.Name -eq 'repols.exe' -and $_.Directory.Name -eq 'release' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $binary) {
    Write-Fail 'FAIL: release binary is missing. Run build.ps1.'
    exit 1
}

$template = Join-Path $root 'template'
if (-not (Test-Path -LiteralPath $template -PathType Container)) {
    Write-Fail 'FAIL: core/template is missing'
    exit 1
}
if (-not (Test-Path -LiteralPath (Join-Path $template '.git') -PathType Container)) {
    Write-Fail 'FAIL: core/template is not a git repository'
    exit 1
}

$dirty = & git -C $template status --porcelain
if ($LASTEXITCODE -ne 0) {
    Write-Fail 'FAIL: git status failed in core/template'
    exit 1
}
if ($dirty -and -not $Force) {
    Write-Fail 'FAIL: core/template has a dirty tree. Use --force to pack it anyway.'
    exit 1
}
if ($dirty) {
    Write-Info 'WARN: core/template has a dirty tree and --force was set'
}

$dist = Join-Path $root 'dist'
$package = Join-Path $dist "repols-$version-windows-x64.zip"
if ((Test-Path -LiteralPath $package) -and -not $Force) {
    Write-Fail "FAIL: $package already exists. Use --force to replace it."
    exit 1
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$stage = Join-Path ([System.IO.Path]::GetTempPath()) ("repols-package-" + [guid]::NewGuid().ToString('n'))
New-Item -ItemType Directory -Path $stage -Force | Out-Null
try {
    $templateZip = Join-Path $stage 'template.zip'
    if (Test-Path -LiteralPath $templateZip) { Remove-Item -LiteralPath $templateZip -Force }
    [System.IO.Compression.ZipFile]::CreateFromDirectory($template, $templateZip)
    Copy-Item -LiteralPath $binary -Destination (Join-Path $stage 'repols.exe') -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'install.ps1') -Destination (Join-Path $stage 'install.ps1') -Force
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    if (Test-Path -LiteralPath $package) { Remove-Item -LiteralPath $package -Force }
    [System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $package)
}
finally {
    if (Test-Path -LiteralPath $stage) {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}

Write-Info "OK   package: $package"
Write-Info 'Summary: package finished'
exit 0
