<#
.SYNOPSIS
Builds the registry archive and checks its contents against the tracked library sources.
#>
$ErrorActionPreference = 'Stop'
$metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Cannot read Cargo metadata.' }
$package = $metadata.packages | Where-Object name -CEQ 'msi-path-guard'
if (@($package).Count -ne 1) { throw 'Expected one msi-path-guard library.' }
$stem = "$($package.name)-$($package.version)"
$archive = Join-Path $metadata.target_directory "package/$stem.crate"
cargo package --locked -p msi-path-guard
if ($LASTEXITCODE) { throw 'Cargo package verification failed.' }

$tracked = @(git ls-files -- 'src/*.rs' LICENSE-APACHE LICENSE-MIT README.md)
if ($LASTEXITCODE -or 'src/lib.rs' -cnotin $tracked) { throw 'Cannot enumerate library files.' }
$expected = $tracked + @('Cargo.lock', 'Cargo.toml', 'Cargo.toml.orig')
$entries = @(tar -tf $archive)
if ($LASTEXITCODE) { throw 'Cannot list crate archive.' }
if ("$stem/.cargo_vcs_info.json" -cin $entries) { $expected += '.cargo_vcs_info.json' }
$names = $expected | ForEach-Object { "$stem/$_" }
$diff = Compare-Object -ReferenceObject $names -DifferenceObject $entries -CaseSensitive
if ($diff) { throw "Unexpected package contents. $($diff | Out-String)" }
Get-FileHash -LiteralPath $archive -Algorithm SHA256
