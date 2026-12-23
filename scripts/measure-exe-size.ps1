#requires -Version 7.4
<#
.SYNOPSIS
Mesure la taille de power-plan-sync.exe en release selon plusieurs réglages du profil.

.DESCRIPTION
Chaque variante règle le profil release par variables CARGO_PROFILE_RELEASE_*, sans
toucher à Cargo.toml, et se construit dans son propre dossier cible. La taille d'un même
binaire ne varie pas d'une construction à l'autre ; la durée de construction est donnée à
titre indicatif. Le résultat s'écrit en JSON et, sous GitHub Actions, dans le résumé du job.
#>
[CmdletBinding()]
param(
    [string]$OutputPath = (Join-Path $PSScriptRoot '../target/measure-exe-size.json'),
    [string[]]$Variant = @('actuel', 'lto-thin', 'lto-fat')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))

$variants = [ordered]@{
    'actuel'   = @{}
    'lto-thin' = @{ LTO = 'thin'; CODEGEN_UNITS = '1' }
    'lto-fat'  = @{ LTO = 'fat'; CODEGEN_UNITS = '1' }
}

# Mêmes options que scripts/build-release.ps1, pour mesurer l'exe publié.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$flags = @(
    "--remap-path-prefix=$([IO.Path]::GetFullPath($cargoHome))=cargo",
    "--remap-path-prefix=$([IO.Path]::GetFullPath($rustupHome))=rustup",
    "--remap-path-prefix=$repo=PowerPlanSync",
    '-Clink-arg=/PDBALTPATH:%_PDB%'
)
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1F
Push-Location -LiteralPath $repo
try {
$results = @(foreach ($name in $Variant) {
    if (-not $variants.Contains($name)) { throw "Variante inconnue : $name" }
    $settings = $variants[$name]
    $saved = @{}
    foreach ($key in $settings.Keys) {
        $variable = "CARGO_PROFILE_RELEASE_$key"
        $saved[$variable] = [Environment]::GetEnvironmentVariable($variable)
        [Environment]::SetEnvironmentVariable($variable, $settings[$key])
    }
    $targetDir = Join-Path $repo "target/measure-$name"
    try {
        $watch = [Diagnostics.Stopwatch]::StartNew()
        & cargo build --locked --release --bin power-plan-sync --target-dir $targetDir
        if ($LASTEXITCODE -ne 0) { throw "cargo build a échoué pour $name (code $LASTEXITCODE)." }
        $watch.Stop()
    } finally {
        foreach ($variable in $saved.Keys) {
            [Environment]::SetEnvironmentVariable($variable, $saved[$variable] ?? [NullString]::Value)
        }
    }
    $exe = Get-Item -LiteralPath (Join-Path $targetDir 'release/power-plan-sync.exe')
    [ordered]@{
        variant = $name
        settings = $settings
        bytes = $exe.Length
        sha256 = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash
        buildSeconds = [Math]::Round($watch.Elapsed.TotalSeconds)
    }
})
} finally {
    Pop-Location
    [Environment]::SetEnvironmentVariable('CARGO_ENCODED_RUSTFLAGS', $previousFlags ?? [NullString]::Value)
}

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $OutputPath) | Out-Null
ConvertTo-Json -InputObject $results -Depth 4 | Set-Content -LiteralPath $OutputPath -Encoding utf8

$reference = $results[0].bytes
$lines = @('| Variante | Taille (octets) | Écart | Construction (s) |', '| --- | ---: | ---: | ---: |')
foreach ($result in $results) {
    $delta = if ($reference) { '{0:+0.0;-0.0;0.0} %' -f (100.0 * ($result.bytes - $reference) / $reference) } else { '' }
    $lines += "| $($result.variant) | $($result.bytes) | $delta | $($result.buildSeconds) |"
}
$lines | Write-Output
if ($env:GITHUB_STEP_SUMMARY) {
    @('## Taille de power-plan-sync.exe', '') + $lines | Add-Content -LiteralPath $env:GITHUB_STEP_SUMMARY -Encoding utf8
}
