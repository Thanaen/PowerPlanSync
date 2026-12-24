#requires -Version 7.5

[CmdletBinding()]
param(
    [string]$ApplicationPath = (Join-Path $PSScriptRoot '../target/release/power-plan-sync.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '../dist')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$cargo = Get-Content -LiteralPath (Join-Path $repo 'Cargo.toml') -Raw
$packageSection = [regex]::Match($cargo, '(?ms)^\[package\]\s*(.*?)(?=^\[|\z)')
$versionMatch = [regex]::Match($packageSection.Groups[1].Value, '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?)"\s*$')
if (-not $versionMatch.Success) { throw 'Version de paquet introuvable dans Cargo.toml.' }
$version = $versionMatch.Groups[1].Value
$packageName = "PowerPlanSync-$version-windows-x64"
$output = [IO.Path]::GetFullPath($OutputDirectory)
$destination = Join-Path $output $packageName
$zipPath = "$destination.zip"
$zipHashPath = "$zipPath.sha256"
# Lu par l'application pour se mettre à jour (D21).
$updatePath = Join-Path $output 'update.json'
# Sans version : une mise à jour remplace les fichiers sur place.
$folder = Join-Path $destination 'PowerPlanSync'
$sources = @(
    [pscustomobject]@{ Source = [IO.Path]::GetFullPath($ApplicationPath); Destination = 'power-plan-sync.exe' },
    [pscustomobject]@{ Source = Join-Path $repo 'docs/guide-utilisateur.md'; Destination = 'README.md' },
    [pscustomobject]@{ Source = Join-Path $repo 'LICENSE'; Destination = 'LICENSE' },
    [pscustomobject]@{ Source = Join-Path $repo 'THIRD_PARTY_NOTICES.md'; Destination = 'THIRD_PARTY_NOTICES.md' },
    [pscustomobject]@{ Source = Join-Path $repo 'notices/THIRD_PARTY_LICENSES.txt'; Destination = 'notices/THIRD_PARTY_LICENSES.txt' },
    [pscustomobject]@{ Source = Join-Path $repo 'assets/fonts/OFL.txt'; Destination = 'notices/OFL-Barlow.txt' },
    [pscustomobject]@{ Source = Join-Path $repo 'assets/icons/LICENSE'; Destination = 'notices/LICENSE-Lucide.txt' }
)
foreach ($item in $sources) {
    if (-not (Test-Path -LiteralPath $item.Source -PathType Leaf)) { throw "Fichier requis absent : $($item.Source)" }
}
foreach ($path in @($destination, $zipPath, $zipHashPath, $updatePath)) {
    if (Test-Path -LiteralPath $path) { throw "Destination déjà présente, aucun écrasement autorisé : $path" }
}

# Une mise à jour de dépendance change `Cargo.lock` sans régénérer les notices.
& (Join-Path $PSScriptRoot 'generate-third-party-notices.ps1') -Check

$binary = [IO.File]::ReadAllBytes($sources[0].Source)
if ($binary.Length -lt 64 -or $binary[0] -ne 0x4D -or $binary[1] -ne 0x5A) { throw 'Exécutable Windows invalide.' }
$peOffset = [BitConverter]::ToInt32($binary, 60)
if ($peOffset -lt 0 -or $peOffset -gt $binary.Length - 94 -or [BitConverter]::ToUInt32($binary, $peOffset) -ne 0x00004550) { throw 'En-tête PE invalide.' }
if ([BitConverter]::ToUInt16($binary, $peOffset + 4) -ne 0x8664) { throw 'Le paquet exige un exécutable Windows x64.' }
if ([BitConverter]::ToUInt16($binary, $peOffset + 92) -ne 2) { throw 'Le paquet exige le binaire graphique release, sans console.' }
# Le nom du compte de construction ne doit pas être publié (T043) : le binaire vient de
# scripts/build-release.ps1, qui retire ces chemins.
$text = [Text.Encoding]::UTF8.GetString($binary)
foreach ($buildPath in @($env:USERPROFILE, $repo) | Where-Object { $_ }) {
    if ($text.Contains($buildPath, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Le binaire contient le chemin de construction $buildPath. Construire avec scripts/build-release.ps1."
    }
}

[IO.Directory]::CreateDirectory($output) | Out-Null
$lockPath = Join-Path $output ".$packageName.packaging.lock"
$lock = [IO.File]::Open($lockPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
try {
    foreach ($path in @($destination, $zipPath, $zipHashPath, $updatePath)) {
        if (Test-Path -LiteralPath $path) { throw "Destination déjà présente : $path" }
    }
    [IO.Directory]::CreateDirectory($folder) | Out-Null
    $entries = [Collections.Generic.List[object]]::new()
    foreach ($item in $sources) {
        $target = Join-Path $folder $item.Destination
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target)) | Out-Null
        $sourceHash = (Get-FileHash -LiteralPath $item.Source -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::Copy($item.Source, $target, $false)
        $copiedHash = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($sourceHash -ne $copiedHash) { throw "Le fichier a changé pendant l'assemblage : $($item.Source)" }
        $entries.Add([ordered]@{
            path = $item.Destination
            bytes = ([IO.FileInfo]::new($target)).Length
            sha256 = $copiedHash
        })
    }
    $manifest = [ordered]@{
        schema_version = 1
        application = 'PowerPlanSync'
        version = $version
        platform = 'windows-x64'
        packaged_utc = [DateTime]::UtcNow.ToString('o')
        hash_algorithm = 'SHA-256'
        files = $entries.ToArray()
    } | ConvertTo-Json -Depth 6
    $manifestPath = Join-Path $folder 'manifest.json'
    $manifestStream = [IO.File]::Open($manifestPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try {
        $manifestBytes = [Text.UTF8Encoding]::new($false).GetBytes($manifest + "`n")
        $manifestStream.Write($manifestBytes)
    } finally { $manifestStream.Dispose() }

    $zipStream = [IO.File]::Open($zipPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    $archive = $null
    try {
        $archive = [IO.Compression.ZipArchive]::new($zipStream, [IO.Compression.ZipArchiveMode]::Create, $true)
        foreach ($file in Get-ChildItem -LiteralPath $destination -Recurse -File | Sort-Object FullName) {
            $entryPath = [IO.Path]::GetRelativePath($destination, $file.FullName).Replace('\', '/')
            [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, $entryPath, [IO.Compression.CompressionLevel]::Optimal) | Out-Null
        }
    } finally {
        if ($null -ne $archive) { $archive.Dispose() }
        $zipStream.Dispose()
    }
    $zipHash = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    $hashStream = [IO.File]::Open($zipHashPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try {
        $hashBytes = [Text.UTF8Encoding]::new($false).GetBytes("$zipHash  $([IO.Path]::GetFileName($zipPath))`n")
        $hashStream.Write($hashBytes)
    } finally { $hashStream.Dispose() }
    $update = [ordered]@{
        schema_version = 1
        version = $version
        bytes = ([IO.FileInfo]::new($zipPath)).Length
        sha256 = $zipHash
    } | ConvertTo-Json
    [IO.File]::WriteAllText($updatePath, $update + "`n", [Text.UTF8Encoding]::new($false))
    [pscustomobject]@{ Directory = $folder; Update = $updatePath; Archive = $zipPath; ArchiveSha256 = $zipHash; Manifest = $manifestPath }
} finally {
    $lock.Dispose()
    [IO.File]::Delete($lockPath)
}
