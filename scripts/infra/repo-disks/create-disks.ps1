# create-disks.ps1 — cria o volume R: em espelho dos dois Samsung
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

$script:Members = @(
    @{ Model = 'MZAMX512HCLV-00BL2'; Serials = @('S7H3NF0YA02861', '0025387A51B0544E') },
    @{ Model = 'MZVL2512HCJQ-00BH1'; Serials = @('S63ZNX0XA27571', '002538BA41B0DE6A') }
)
$script:ExpectedSize = [int64]512110190592
$script:PoolName = 'Repository'
$script:DiskName = 'Repository'

function Show-Usage {
    @"
Usage: create-disks.ps1 [-Quiet] [-Force] [-Log <path>] [-Ssh] [-Help]

Creates R: as a two-way mirror of the two Samsung repository disks.

Options:
  -Quiet, -q     Does not ask. Destructive action requires -Force
  -Force, -f     Authorizes the destructive action with -Quiet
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

function Normalize-Serial {
    param([string]$Value)
    if ([string]::IsNullOrWhiteSpace($Value)) { return '' }
    return (($Value -replace '[^A-Za-z0-9]', '')).ToUpperInvariant()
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

function Find-MemberDisk {
    param($Member, $Disks)
    foreach ($disk in $Disks) {
        $name = [string]$disk.FriendlyName
        $serial = Normalize-Serial ([string]$disk.SerialNumber)
        if ($name -notlike "*$($Member.Model)*") { continue }
        foreach ($wanted in $Member.Serials) {
            if ($serial -eq (Normalize-Serial $wanted)) {
                return $disk
            }
        }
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

$root = Find-RepoRoot
if (-not $root) {
    Write-Fail 'FAIL repository root not found (markers: spec-root.md + rules.md)'
    exit 1
}

if (-not $Quiet) {
    Show-ScriptHeader 'create-disks.ps1' 'Creates R: from the two Samsung repository disks' $root
}

$physical = @(Get-PhysicalDisk)
$disks = @(Get-Disk)
$found = @()
foreach ($member in $script:Members) {
    $match = Find-MemberDisk $member $physical
    if (-not $match) {
        Write-Fail ("FAIL {0} was not found." -f $member.Serials[0])
        exit 1
    }
    $disk = $disks | Where-Object { (Normalize-Serial $_.SerialNumber) -eq (Normalize-Serial $match.SerialNumber) } | Select-Object -First 1
    if (-not $disk) {
        $disk = $disks | Where-Object { $_.FriendlyName -like "*$($member.Model)*" } | Select-Object -First 1
    }
    if (-not $disk) {
        Write-Fail ("FAIL {0} was not found." -f $member.Serials[0])
        exit 1
    }
    $found += [pscustomobject]@{
        Member = $member
        Physical = $match
        Disk = $disk
    }
}

foreach ($item in $found) {
    $line = '{0} {1} {2} {3}' -f $item.Physical.FriendlyName, $item.Physical.SerialNumber, $item.Physical.Size, $item.Physical.HealthStatus
    Write-Info $line
    if ($item.Disk.IsBoot -or $item.Disk.IsSystem) {
        Write-Fail ("FAIL {0} is the boot or system disk." -f $item.Physical.SerialNumber)
        exit 1
    }
    if ($item.Physical.HealthStatus -ne 'Healthy') {
        Write-Fail ("FAIL {0} is not Healthy." -f $item.Physical.SerialNumber)
        exit 1
    }
}

if ([int64]$found[0].Physical.Size -ne [int64]$found[1].Physical.Size -or [int64]$found[0].Physical.Size -ne $script:ExpectedSize) {
    Write-Fail 'FAIL The two disks do not have the same capacity.'
    exit 1
}

$volumeR = Get-Volume -DriveLetter R -ErrorAction SilentlyContinue
if ($volumeR) {
    Write-Fail 'FAIL Drive letter R: is already in use.'
    exit 1
}

$pool = Get-StoragePool -FriendlyName $script:PoolName -ErrorAction SilentlyContinue
$virtual = Get-VirtualDisk -FriendlyName $script:DiskName -ErrorAction SilentlyContinue
if ($pool -or $virtual) {
    Write-Fail 'FAIL The repository pool or volume already exists.'
    exit 1
}

Write-Info 'This will erase both repository disks and create R:.'

$interactive = Test-Interactive
if (-not $interactive) {
    if (-not $Force) {
        Write-Fail 'FAIL --quiet requires --force.'
        exit 1
    }
} else {
    $go = Read-Confirm 'Create the repository volume? 0 = no, 1 = yes'
    if (-not $go) {
        Write-Info 'SKIP volume was not created.'
        exit 0
    }
}

$physicalDisks = @($found | ForEach-Object { $_.Physical })
$subsystem = Get-StorageSubSystem | Select-Object -First 1
New-StoragePool -FriendlyName $script:PoolName -StorageSubSystemFriendlyName $subsystem.FriendlyName -PhysicalDisks $physicalDisks | Out-Null
New-VirtualDisk -StoragePoolFriendlyName $script:PoolName -FriendlyName $script:DiskName -ResiliencySettingName Mirror -NumberOfDataCopies 2 -UseMaximumSize | Out-Null
$virtualDisk = Get-VirtualDisk -FriendlyName $script:DiskName
$disk = Get-Disk | Where-Object { $_.UniqueId -eq $virtualDisk.UniqueId } | Select-Object -First 1
if (-not $disk) {
    $disk = Get-Disk | Where-Object { $_.FriendlyName -eq $script:DiskName } | Select-Object -First 1
}
if ($disk.PartitionStyle -eq 'RAW') {
    Initialize-Disk -Number $disk.Number -PartitionStyle GPT | Out-Null
}
$partition = New-Partition -DiskNumber $disk.Number -DriveLetter R -UseMaximumSize
Format-Volume -Partition $partition -FileSystem ReFS -NewFileSystemLabel 'Repository' -SetIntegrityStreams $false -Confirm:$false | Out-Null
try {
    Format-Volume -DriveLetter R -FileSystem ReFS -NewFileSystemLabel 'Repository' -DevDrive -Confirm:$false | Out-Null
} catch {
    Write-Info 'WARN Dev Drive format was not applied on the second pass.'
}
Set-FileIntegrity -FileName 'R:\' -Enable $false -ErrorAction SilentlyContinue
Write-Info 'OK R: Repository created.'
$created = Get-Volume -DriveLetter R
Write-Info ("OK letter={0} label={1} fs={2}" -f $created.DriveLetter, $created.FileSystemLabel, $created.FileSystem)
exit 0
