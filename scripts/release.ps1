# Builds the files of a release into dist\ : installer, portable zip, checksums.
#
#   powershell -ExecutionPolicy Bypass -File scripts\release.ps1 -Iscc C:\path\to\ISCC.exe

param([Parameter(Mandatory)] [string] $Iscc)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
$dist = Join-Path $root 'dist'
$target = 'x86_64-pc-windows-msvc'
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(.+?)"').Groups[1].Value
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }

if (Test-Path $dist) { Remove-Item $dist -Recurse -Force }
New-Item -ItemType Directory $dist | Out-Null

# Rust writes source paths into the program: keep the name of this account out of them.
# This variable replaces the flags of .cargo\config.toml, so they are repeated here.
$env:CARGO_ENCODED_RUSTFLAGS = @(
    '-C', 'target-feature=+crt-static',
    '-C', 'link-arg=/DEPENDENTLOADFLAG:0x800',
    "--remap-path-prefix=$env:USERPROFILE=home",
    "--remap-path-prefix=$cargoHome=cargo",
    "--remap-path-prefix=$root=balai"
) -join [char]0x1f
cargo build --release --locked
if ($LASTEXITCODE) { throw 'cargo build failed' }
$env:CARGO_ENCODED_RUSTFLAGS = $null

$exe = Join-Path $root 'target\release\balai.exe'
$text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($exe))
foreach ($private in $env:USERPROFILE, $env:USERPROFILE.Replace('\', '/'), $root) {
    if ($text.IndexOf($private, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        throw "The program contains a local path: $private"
    }
}

# Licences of everything linked into the program.
$notices = New-Object Text.StringBuilder
[void]$notices.AppendLine("Balai $version includes the following third-party work.`r`n")
[void]$notices.AppendLine("==== Inter (font) ====`r`n")
[void]$notices.AppendLine([IO.File]::ReadAllText((Join-Path $root 'assets\fonts\LICENSE.txt')))
$used = cargo tree --locked -e normal --target $target --prefix none -f '{p}' |
    ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
$packages = (cargo metadata --locked --format-version 1 --filter-platform $target | ConvertFrom-Json).packages
foreach ($package in $packages | Sort-Object name) {
    if ($package.name -eq 'balai' -or "$($package.name) v$($package.version)" -notin $used) { continue }
    [void]$notices.AppendLine("==== $($package.name) $($package.version) ($($package.license)) ====")
    [void]$notices.AppendLine("$($package.repository)`r`n")
    $folder = Split-Path $package.manifest_path
    foreach ($file in Get-ChildItem $folder -File | Where-Object Name -Match '^(LICEN[SC]E|COPYING|NOTICE)') {
        [void]$notices.AppendLine([IO.File]::ReadAllText($file.FullName))
    }
}
[IO.File]::WriteAllText((Join-Path $dist 'THIRD-PARTY-NOTICES.txt'), $notices.ToString())

& $Iscc /Qp "/DAppVersion=$version" installer\balai.iss
if ($LASTEXITCODE) { throw 'Inno Setup failed' }

Compress-Archive -Path $exe, (Join-Path $root 'LICENSE'), (Join-Path $dist 'THIRD-PARTY-NOTICES.txt') `
    -DestinationPath (Join-Path $dist "Balai-$version-portable.zip")

$sums = Get-ChildItem $dist -File | Where-Object Extension -In '.exe', '.zip' | ForEach-Object {
    "$((Get-FileHash $_.FullName).Hash.ToLower())  $($_.Name)"
}
# Unix line endings: sha256sum rejects the others.
[IO.File]::WriteAllText((Join-Path $dist 'SHA256SUMS.txt'), ($sums -join "`n") + "`n")
Get-ChildItem $dist | Select-Object Name, Length
