# assemble-mini-repo.ps1 — monta o mini-repo com _ no nome de cada arquivo
$ErrorActionPreference = 'Stop'

$Dest = $null
$Help = $false
$Quiet = $false
$Force = $false
$Ssh = $false
$Log = $null

function Show-Usage {
    @"
Uso: assemble-mini-repo.ps1 --dest <pasta> [--quiet] [--force] [--ssh] [--log <arquivo>] [--help]

Monta o mini-repo: copia a arvore do template, poe _ no inicio do nome de cada arquivo e preserva o git do destino.

Opcoes:
  --dest <pasta>   Obrigatorio. Unico lugar em que o script escreve
  --quiet, -q      Nao pergunta
  --force, -f      Permite destino que ja existe e nao tem .git
  --ssh            Sem terminal. Exige --log
  --log <arquivo>  Copia stdout e stderr para o arquivo
  --help, -h       Mostra esta ajuda
"@
}

for ($i = 0; $i -lt $args.Count; $i++) {
    $a = [string]$args[$i]
    switch ($a) {
        { $_ -in '--help', '-h' } { $Help = $true; break }
        { $_ -in '--quiet', '-q' } { $Quiet = $true; break }
        { $_ -in '--force', '-f' } { $Force = $true; break }
        '--ssh' { $Ssh = $true; break }
        '--dest' {
            if ($i + 1 -ge $args.Count) { $script:Unknown = '--dest'; break }
            $i++
            $Dest = [string]$args[$i]
            break
        }
        '--log' {
            if ($i + 1 -ge $args.Count) { $script:Unknown = '--log'; break }
            $i++
            $Log = [string]$args[$i]
            break
        }
        default {
            $script:Unknown = $a
            break
        }
    }
}

function Write-Out([string]$Message) {
    Write-Host $Message
    if ($Log) {
        [IO.File]::AppendAllText($Log, $Message + "`n", (New-Object System.Text.UTF8Encoding $false))
    }
}

function Write-Err([string]$Message) {
    [Console]::Error.WriteLine($Message)
    if ($Log) {
        [IO.File]::AppendAllText($Log, $Message + "`n", (New-Object System.Text.UTF8Encoding $false))
    }
}

function Fail([string]$Message) {
    Write-Err "FAIL: $Message"
    exit 1
}

if ($Help) {
    Show-Usage
    exit 0
}

if ($script:Unknown) {
    Fail "argumento desconhecido: $($script:Unknown)"
}

if ($Ssh -and -not $Log) {
    Fail "--ssh exige --log"
}

if (-not $Dest) {
    Fail "--dest e obrigatorio"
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

function Get-Full([string]$Path) {
    [IO.Path]::GetFullPath($Path).TrimEnd('\', '/')
}

function Get-Rel([string]$Root, [string]$Full) {
    $base = (Get-Full $Root) + [IO.Path]::DirectorySeparatorChar
    $full = [IO.Path]::GetFullPath($Full)
    if (-not $full.StartsWith($base, [StringComparison]::OrdinalIgnoreCase)) {
        return $null
    }
    return ($full.Substring($base.Length) -replace '\\', '/')
}

function Get-DestRel([string]$Rel) {
    $parts = $Rel -split '/'
    $parts[-1] = '_' + $parts[-1]
    return ($parts -join '/')
}

function Test-UnderGit([string]$Rel) {
    return ($Rel -eq '.git' -or $Rel.StartsWith('.git/'))
}

$root = Find-RepoRoot
if (-not $root) {
    Fail 'raiz do repositorio nao encontrada (marcadores: spec-root.md + rules.md)'
}

$rootFull = Get-Full $root
$destFull = Get-Full $Dest
if ($destFull.Equals($rootFull, [StringComparison]::OrdinalIgnoreCase)) {
    Fail '--dest nao pode ser a raiz do template'
}

if ($Log) {
    $logParent = Split-Path -Parent $Log
    if ($logParent -and -not (Test-Path -LiteralPath $logParent)) {
        Fail "pasta do --log nao existe: $logParent"
    }
    if (-not (Test-Path -LiteralPath $Log)) {
        [IO.File]::WriteAllText($Log, '', (New-Object System.Text.UTF8Encoding $false))
    }
}

Write-Out 'assemble-mini-repo.ps1 — montar o mini-repo com _ no nome de cada arquivo'
if ($Quiet) {
    Write-Out 'OK modo: quiet'
}

$sourceFiles = New-Object System.Collections.Generic.List[string]
$sourceDirs = New-Object System.Collections.Generic.HashSet[string]
$expected = New-Object System.Collections.Generic.HashSet[string]

function Add-Source([string]$Dir) {
    foreach ($item in (Get-ChildItem -LiteralPath $Dir -Force)) {
        if ($item.Name -eq '.git' -and $item.PSIsContainer) { continue }
        $full = $item.FullName
        $itemFull = Get-Full $full
        if ($itemFull.Equals($destFull, [StringComparison]::OrdinalIgnoreCase) -or $itemFull.StartsWith($destFull + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
            continue
        }
        $rel = Get-Rel $rootFull $full
        if (-not $rel -or (Test-UnderGit $rel)) { continue }
        if ($item.PSIsContainer) {
            [void]$sourceDirs.Add($rel)
            Add-Source $full
            continue
        }
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            Write-Out "WARN: symlink ignorado: $rel"
            continue
        }
        $sourceFiles.Add($rel)
        [void]$expected.Add((Get-DestRel $rel))
    }
}

Add-Source $rootFull

$destExisted = Test-Path -LiteralPath $destFull
if ($destExisted -and -not (Test-Path -LiteralPath $destFull -PathType Container)) {
    Fail "--dest existe e nao e pasta: $Dest"
}

$gitDir = Join-Path $destFull '.git'
$hasGit = Test-Path -LiteralPath $gitDir
if ($destExisted -and -not $hasGit -and -not $Force) {
    Fail 'destino existe e nao tem .git; use --force'
}

if (-not $destExisted) {
    New-Item -ItemType Directory -Path $destFull -Force | Out-Null
    Write-Out "OK pasta: $destFull"
}

if (-not $hasGit) {
    & git init $destFull
    if ($LASTEXITCODE -ne 0) { Fail 'git init falhou' }
    Write-Out 'OK git: iniciado'
}
else {
    Write-Out 'OK git: preservado'
}

$utf8 = New-Object System.Text.UTF8Encoding $false
foreach ($rel in $sourceFiles) {
    $destRel = Get-DestRel $rel
    $from = Join-Path $rootFull ($rel -replace '/', [IO.Path]::DirectorySeparatorChar)
    $to = Join-Path $destFull ($destRel -replace '/', [IO.Path]::DirectorySeparatorChar)
    $parent = Split-Path -Parent $to
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    [IO.File]::Copy($from, $to, $true)
}

foreach ($dirRel in $sourceDirs) {
    $to = Join-Path $destFull ($dirRel -replace '/', [IO.Path]::DirectorySeparatorChar)
    if (-not (Test-Path -LiteralPath $to)) {
        New-Item -ItemType Directory -Path $to -Force | Out-Null
    }
}

function Remove-Stale([string]$Dir) {
    foreach ($item in @(Get-ChildItem -LiteralPath $Dir -Force)) {
        if ($item.Name -eq '.git' -and $item.PSIsContainer) { continue }
        if ($Log) {
            $logFull = Get-Full $Log
            if ((Get-Full $item.FullName).Equals($logFull, [StringComparison]::OrdinalIgnoreCase)) { continue }
        }
        if ($item.PSIsContainer) {
            Remove-Stale $item.FullName
            continue
        }
        $rel = Get-Rel $destFull $item.FullName
        if (-not $rel) { continue }
        if ($rel -eq '.template-version' -or $rel -eq 'template-changes.md') { continue }
        if ($item.Name.StartsWith('_') -and -not $expected.Contains($rel)) {
            Remove-Item -LiteralPath $item.FullName -Force
            Write-Out "OK removido: $rel"
        }
    }
}

Remove-Stale $destFull

$dirs = @(Get-ChildItem -LiteralPath $destFull -Force -Recurse -Directory | Sort-Object { $_.FullName.Length } -Descending)
foreach ($dir in $dirs) {
    $rel = Get-Rel $destFull $dir.FullName
    if (-not $rel -or (Test-UnderGit $rel)) { continue }
    if ($sourceDirs.Contains($rel)) { continue }
    $left = @(Get-ChildItem -LiteralPath $dir.FullName -Force)
    if ($left.Count -eq 0) {
        Remove-Item -LiteralPath $dir.FullName -Force
        Write-Out "OK pasta removida: $rel"
    }
}

$versionPath = Join-Path $destFull '.template-version'
if (Test-Path -LiteralPath $versionPath) {
    Write-Out 'OK .template-version: mantido'
}
else {
    [IO.File]::WriteAllText($versionPath, "1.0.0`n", $utf8)
    Write-Out 'OK .template-version: criado'
}

$changesPath = Join-Path $destFull 'template-changes.md'
if (Test-Path -LiteralPath $changesPath) {
    Write-Out 'OK template-changes.md: mantido'
}
else {
    $today = Get-Date -Format 'yyyy-MM-dd'
    $body = @"
# template-changes.md

## 1.0.0 — $today

- **Versão:** 1.0.0
- **Data:** $today
- **O que mudou:** primeira montagem do mini-repo a partir do template.
- **Por quê:** o mini-repo passa a ter git próprio e um ``_`` no início do nome de cada arquivo.
- **Arquivos afetados:** a árvore do template, exceto ``.git``.
- **O que a IA do repo alvo deve fazer:** tirar exatamente um ``_`` do início do nome ao levar um arquivo para o lugar dele. Em conflito, vale a norma local daquele repo.
"@
    $body = $body.Replace("`r`n", "`n").TrimEnd() + "`n"
    [IO.File]::WriteAllText($changesPath, $body, $utf8)
    Write-Out 'OK template-changes.md: criado'
}

Write-Out "OK arquivos: $($sourceFiles.Count)"
exit 0
