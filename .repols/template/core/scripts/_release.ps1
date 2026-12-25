# release.ps1 — esqueleto do release local. O repo preenche as regras.
$ErrorActionPreference = 'Stop'

$LocalDest = $null
$Quiet = $false
$Help = $false
$Unknown = $null

function Show-Usage {
    @"
Usage: release.ps1 --local-dest <folder> [--quiet] [--help]

Runs this repository's local release. The skeleton fails until the repository fills the rules.
--local-dest is the common folder saved by repols release --path. The script may ignore it when this product copies nothing there.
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

function Fail([string]$Message) {
    [Console]::Error.WriteLine("FAIL: $Message")
    exit 1
}

if ($Help) {
    Show-Usage
    exit 0
}

if ($Unknown) {
    Fail "unknown argument: $Unknown"
}

if (-not $LocalDest) {
    Fail "--local-dest is required"
}

if (-not $Quiet) {
    Write-Host "Release path: $LocalDest"
}

Fail "this repository has not filled core/scripts/release.ps1"
