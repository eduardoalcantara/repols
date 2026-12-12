# test.ps1 — roda cargo test e a fumaça do binário repols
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
Uso: test.ps1 [-Quiet] [-Force] [-Log <caminho>] [-Ssh] [-Help]

Executa cargo test e confere a ajuda sem parâmetros e o list.

Opções:
  -Quiet, -q     Silencia a identificação e o progresso
  -Force, -f     Aceito para o mesmo contrato dos outros scripts; os testes rodam do mesmo jeito
  -Log <caminho> Copia a saída para o arquivo indicado
  -Ssh           Não limpa a tela e não faz perguntas
  -Help, -h      Mostra esta ajuda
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

function Invoke-Captured {
    param([string]$File, [string]$Arguments = '')
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $File
    $start.Arguments = $Arguments
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $proc = [Diagnostics.Process]::Start($start)
    $script:CapturedText = $proc.StandardOutput.ReadToEnd()
    $proc.WaitForExit()
    $script:CapturedCode = $proc.ExitCode
}

function Add-Check {
    param([string]$Name, [bool]$Ok, [string]$Detail)
    $script:Checks++
    if ($Ok) {
        Write-Info "OK   $Name"
    }
    else {
        $script:Failed++
        Write-Fail "FAIL $Name — $Detail"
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
        Write-Fail 'FAIL: table-cli.exe não encontrado para desenhar o cabeçalho'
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
        Write-Fail 'FAIL: table-cli.exe não desenhou o cabeçalho'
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

$script:ProductRoot = Find-ProductRoot
if (-not $script:ProductRoot) {
    Write-Fail 'FAIL: raiz do produto não encontrada (marcador: Cargo.toml do repols em /core)'
    exit 1
}

Show-ScriptHeader 'test.ps1' 'Executa os testes do repols' $script:ProductRoot
Write-Info "Raiz do produto: $script:ProductRoot"
if ($Force) {
    Write-Info 'OK   -Force aceito; os testes rodam do mesmo jeito'
}

$script:Checks = 0
$script:Failed = 0

Push-Location $script:ProductRoot
try {
    $cargoLog = Join-Path ([IO.Path]::GetTempPath()) 'repols-cargo-test.txt'
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    if ($Quiet) {
        & cargo test --quiet *> $cargoLog
    }
    else {
        & cargo test
    }
    $cargoCode = $LASTEXITCODE
    $ErrorActionPreference = $previousPreference
    if ($cargoCode -ne 0) {
        if ($Quiet -and (Test-Path -LiteralPath $cargoLog)) {
            Write-Fail (Get-Content -LiteralPath $cargoLog -Raw)
        }
        Write-Fail 'FAIL: cargo test'
        exit 1
    }
    if ($Quiet -and $script:LogFile -and (Test-Path -LiteralPath $cargoLog)) {
        Get-Content -LiteralPath $cargoLog | Add-Content -LiteralPath $script:LogFile -Encoding utf8
    }
}
finally {
    Pop-Location
}
Add-Check 'cargo test' $true ''

$script:Binary = $null
Push-Location $script:ProductRoot
try {
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $buildLines = @(& cargo build --message-format=json 2>&1)
    $buildCode = $LASTEXITCODE
    $ErrorActionPreference = $previousPreference
    if ($buildCode -ne 0) {
        Write-Fail 'FAIL: cargo build'
        exit 1
    }
    foreach ($line in $buildLines) {
        try {
            $message = $line | ConvertFrom-Json
        }
        catch {
            continue
        }
        $reason = ''
        $executable = ''
        if ($message.PSObject.Properties.Name -contains 'reason') {
            $reason = [string]$message.reason
        }
        if ($message.PSObject.Properties.Name -contains 'executable' -and $message.executable) {
            $executable = [string]$message.executable
        }
        if ($reason -eq 'compiler-artifact' -and $executable) {
            $script:Binary = $executable
        }
    }
}
finally {
    Pop-Location
}

if (-not $script:Binary -or -not (Test-Path -LiteralPath $script:Binary)) {
    Write-Fail 'FAIL: binário de teste ausente após cargo build'
    exit 1
}

Invoke-Captured $script:Binary
$helpOk = ($script:CapturedCode -eq 0) -and $script:CapturedText.Contains('list') -and $script:CapturedText.Contains('scan')
Add-Check 'ajuda sem parâmetros' ([bool]$helpOk) "código $script:CapturedCode"
Invoke-Captured $script:Binary 'list'
$listOk = ($script:CapturedCode -eq 0) -and $script:CapturedText.Contains('MANAGED REPOSITORIES')
Add-Check 'list sem fetch' ([bool]$listOk) "código $script:CapturedCode"

Write-Info "Resumo: $($script:Checks) verificações, $($script:Failed) falhas"
if ($script:Failed -gt 0) {
    exit 1
}
exit 0
