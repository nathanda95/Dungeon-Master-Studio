param(
    [Parameter(Mandatory = $true)]
    [string] $Destination
)

$ErrorActionPreference = 'Stop'
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
    throw 'La compilation NSIS doit être lancée dans un terminal Windows.'
}
if (Test-Path -LiteralPath $Destination) {
    throw 'Choisissez un nouveau dossier pour les fichiers de livraison.'
}
$dmsRepo = Split-Path -Parent $PSScriptRoot
$dmsDestination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
Push-Location -LiteralPath $dmsRepo
try {
    & pnpm install --frozen-lockfile
    if ($LASTEXITCODE -ne 0) { throw 'Échec de l’installation pnpm.' }
    $dmsStarted = [datetime]::UtcNow
    & pnpm tauri build --config src-tauri/tauri.release.conf.json --target x86_64-pc-windows-msvc -- --locked
    if ($LASTEXITCODE -ne 0) { throw 'Échec du build Tauri.' }
    $dmsBundle = Join-Path $dmsRepo 'src-tauri\target\x86_64-pc-windows-msvc\release\bundle\nsis'
    $dmsInstallers = @(
        Get-ChildItem -LiteralPath $dmsBundle -File -Filter '*0.1.0*x64*setup.exe' |
            Where-Object LastWriteTimeUtc -GE $dmsStarted
    )
    if ($dmsInstallers.Count -ne 1) { throw 'Un installateur NSIS x64 neuf est attendu.' }

    $dmsJsLicenses = & pnpm licenses list --prod --json
    if ($LASTEXITCODE -ne 0) { throw 'Inventaire des licences frontend indisponible.' }
    $dmsRustMetadata = & cargo metadata --format-version 1 --locked --manifest-path src-tauri/Cargo.toml --filter-platform x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'Inventaire des licences Rust indisponible.' }
    $dmsRustPackages = ($dmsRustMetadata | ConvertFrom-Json).packages |
        Select-Object name, version, license, repository, source

    New-Item -ItemType Directory -Path $dmsDestination | Out-Null
    $dmsInstaller = Join-Path $dmsDestination $dmsInstallers[0].Name
    Copy-Item -LiteralPath $dmsInstallers[0].FullName -Destination $dmsInstaller
    Copy-Item -LiteralPath (Join-Path $dmsRepo 'public\licenses') -Destination (Join-Path $dmsDestination 'licenses') -Recurse
    Copy-Item -LiteralPath (Join-Path $dmsRepo 'docs\release-v0.1.0.md') -Destination $dmsDestination
    $dmsJsLicenses | Set-Content -LiteralPath (Join-Path $dmsDestination 'licenses-frontend.json') -Encoding UTF8
    $dmsRustPackages | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath (Join-Path $dmsDestination 'licenses-rust.json') -Encoding UTF8
    $dmsHash = Get-FileHash -LiteralPath $dmsInstaller -Algorithm SHA256
    "$($dmsHash.Hash.ToLowerInvariant())  $($dmsInstallers[0].Name)" |
        Set-Content -LiteralPath (Join-Path $dmsDestination 'SHA256SUMS.txt') -Encoding Ascii
    Get-Item -LiteralPath $dmsInstaller
} finally {
    Pop-Location
}
