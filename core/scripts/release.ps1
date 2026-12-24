# release.ps1 — compila o repols em release e copia o executável para --local-dest
$ErrorActionPreference = 'Stop'

$LocalDest = $null
$Quiet = $false
$Help = $false
$Unknown = $null

function Show-Usage {
    @"
Usage: release.ps1 --local-dest <folder> [--quiet] [--help]

Builds the repols release binary and copies it to the folder saved by repols release --path.

Options:
  --local-dest <folder>  Destination folder. Required
  --quiet, -q            Hides the identification and the progress
  --help, -h             Shows this help
"@
}

for ($i = 0; $i -lt $args.Count; $i++) {
    $a = [string]$args[$i]
    switch ($a) {
        { $_ -in '--help', '-h' } { $Help = $true; break }
        { $_ -in '--quiet', '-q' } { $Quiet = $true; break }
        '--local-dest' {
            if ($i + 1 -ge $args.Count) { $Unknown = '--local-dest'; break }
            $i++
            $LocalDest = [string]$args[$i]
            break
        }
        default { $Unknown = $a; break }
    }
}

function Write-Info {
    param([string]$Message)
    if (-not $Quiet) {
        Write-Host $Message
    }
}

function Write-Fail {
    param([string]$Message)
    [Console]::Error.WriteLine($Message)
}

function Fail([string]$Message) {
    Write-Fail "FAIL: $Message"
    exit 1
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
        Fail 'table-cli.exe was not found to draw the header'
    }
    $payload = "| Field | Value |`n| --- | --- |`n| Script | $ScriptName |`n| Purpose | $Purpose |"
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $lines = @(& $exe -i $payload --format md --style single --no-color --align left --width auto 2>&1)
    $code = $LASTEXITCODE
    $lines = @($lines | ForEach-Object { [string]$_ })
    $ErrorActionPreference = $previous
    if ($code -ne 0) {
        Fail 'table-cli.exe did not draw the header'
    }
    foreach ($line in $lines) { Write-Info $line }
}

function Build-ReleaseBinary {
    param([string]$Root)
    $binary = $null
    Push-Location $Root
    try {
        $previousPreference = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        $cargoLines = @(& cargo build --release --message-format=json 2>&1)
        $cargoCode = $LASTEXITCODE
        $ErrorActionPreference = $previousPreference
        if (-not $Quiet) {
            foreach ($line in $cargoLines) {
                $text = [string]$line
                if ($text -notmatch '^\s*\{') {
                    Write-Host $text
                }
            }
        }
        if ($cargoCode -ne 0) {
            Fail 'cargo build --release'
        }
        foreach ($line in $cargoLines) {
            try {
                $message = $line | ConvertFrom-Json
            }
            catch {
                continue
            }
            if ($message.reason -eq 'compiler-artifact' -and $message.executable) {
                $binary = [string]$message.executable
            }
        }
    }
    finally {
        Pop-Location
    }
    if (-not $binary -or -not (Test-Path -LiteralPath $binary)) {
        Fail "binary was not produced: $binary"
    }
    return $binary
}

if ($Help) {
    Show-Usage
    exit 0
}

if ($Unknown) {
    Fail "unknown argument: $Unknown"
}

if (-not $LocalDest) {
    Fail '--local-dest is required'
}

$root = Find-ProductRoot
if (-not $root) {
    Fail 'product root not found (marker: repols Cargo.toml in /core)'
}

if (-not $Quiet) {
    Show-ScriptHeader 'release.ps1' 'Builds the repols release binary and copies it to the local dest' $root
}

$source = Build-ReleaseBinary $root
Write-Info "OK   binary: $source"

if (-not (Test-Path -LiteralPath $LocalDest)) {
    New-Item -ItemType Directory -Path $LocalDest -Force | Out-Null
}

$destBin = Join-Path $LocalDest 'repols.exe'
Copy-Item -LiteralPath $source -Destination $destBin -Force
Write-Info "OK   copied: $source"
Write-Info "OK   dest: $destBin"
Write-Info 'Summary: release build and copy finished'
exit 0
