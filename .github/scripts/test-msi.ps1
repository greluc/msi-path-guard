<#
.SYNOPSIS
Builds and validates the example MSI, with opt-in lifecycle tests on hosted Windows runners.
#>
param(
    [Parameter(Mandatory)][string]$Helper,
    [Parameter(Mandatory)][string]$Directory,
    [string]$Wix = 'wix',
    [switch]$Smoke
)

$ErrorActionPreference = 'Stop'
if (!$IsWindows) { throw 'MSI authoring requires Windows.' }

function Get-HelperArchitecture {
    param([string]$Path)
    $stream = [IO.File]::OpenRead($Path)
    try {
        $reader = [System.Reflection.PortableExecutable.PEReader]::new($stream)
        try {
            if ($reader.PEHeaders.PEHeader.Subsystem -ne 'WindowsGui') {
                throw 'Expected a Windows GUI subsystem helper.'
            }
            switch ($reader.PEHeaders.CoffHeader.Machine) {
                'Amd64' { return 'x64' }
                'Arm64' { return 'arm64' }
                default { throw 'Expected an x64 or ARM64 helper.' }
            }
        }
        finally { $reader.Dispose() }
    }
    finally { $stream.Dispose() }
}

function Assert-DisposableRunner {
    param([string]$Architecture, [string]$Output)
    $native = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
    if ($env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_ENVIRONMENT -cne 'github-hosted' -or
        $env:RUNNER_OS -cne 'Windows' -or $env:RUNNER_ARCH -ine $Architecture -or
        $native -ine $Architecture -or ![Environment]::Is64BitProcess -or
        $env:GITHUB_RUN_ID -cnotmatch '\A[1-9][0-9]*\z' -or $env:GITHUB_RUN_ATTEMPT -cnotmatch '\A[1-9][0-9]*\z' -or
        $env:MSI_PATH_GUARD_SMOKE -cne "$($env:GITHUB_RUN_ID):$($env:GITHUB_RUN_ATTEMPT)") {
        throw 'Installation requires explicit acknowledgement on a matching disposable hosted Windows runner.'
    }
    $root = (Get-Item -LiteralPath $env:RUNNER_TEMP).FullName.TrimEnd('\') + '\'
    if (!$Output.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Use a new MSI output directory under RUNNER_TEMP.'
    }
}

function Get-UserPath {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
    try {
        $options = [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames
        $value = ${key}?.GetValue('Path', $null, $options)
        $kind = if ($null -ne $value) { $key.GetValueKind('Path') }
        return [pscustomobject]@{ Value = $value; Kind = $kind }
    }
    finally { ${key}?.Dispose() }
}

function Assert-ExampleState {
    param([int]$Sequence, $ExpectedPath, [string]$File, [bool]$Installed)
    $state = 'HKCU:\Software\ExampleTools-Installer\PathOwnership'
    $actual = Get-UserPath
    if ((Get-ItemPropertyValue -LiteralPath $state -Name Sequence) -cne "$Sequence" -or
        ![object]::Equals($actual.Value, $ExpectedPath.Value) -or
        ![object]::Equals($actual.Kind, $ExpectedPath.Kind) -or
        (Test-Path -LiteralPath $File -PathType Leaf) -ne $Installed) {
        throw "Unexpected receipt, PATH or file state at sequence $Sequence."
    }
}

function Invoke-ExampleMsi {
    param([string]$Package, [string]$Step, [string]$Mode, [switch]$Rollback)
    $log = Join-Path (Split-Path -Parent $Package) "$Step.log"
    $arguments = @($Mode, ('"{0}"' -f $Package), '/qn', '/norestart', '/liwear', ('"{0}"' -f $log))
    if ($Rollback) { $arguments += 'EXAMPLE_ROLLBACK=1' }
    $process = Start-Process -FilePath "$env:SystemRoot\System32\msiexec.exe" -WindowStyle Hidden `
        -ArgumentList $arguments -Wait -PassThru
    try {
        if ($Rollback) {
            $installFailure = 1603
            if ($process.ExitCode -ne $installFailure -or
                !(Select-String -LiteralPath $log -SimpleMatch 'Expected example rollback.' -Quiet)) {
                throw "Expected a deliberate post-execution failure, got MSI status $($process.ExitCode)."
            }
        }
        elseif ($process.ExitCode -ne 0) { throw "MSI $Step failed with status $($process.ExitCode)." }
    }
    finally { $process.Dispose() }
}

function Test-ExampleLifecycle {
    param([string]$Package, [string]$Upgrade)
    $folder = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Path Guard Example'
    $file = Join-Path $folder 'example.md'
    $entry = "$folder\"
    $original = Get-UserPath
    if ((Test-Path -LiteralPath $folder) -or (Test-Path -LiteralPath 'HKCU:\Software\ExampleTools-Installer') -or
        (Test-Path -LiteralPath 'HKCU:\Software\Path Guard Example') -or ($original.Value -split ';') -contains $entry) {
        throw 'The example requires a clean runner.'
    }
    $installed = [pscustomobject]@{ Value = $entry; Kind = [Microsoft.Win32.RegistryValueKind]::String }
    if ($null -ne $original.Value) {
        $installed.Value += ";$($original.Value)"
        $installed.Kind = $original.Kind
    }

    $registered = $null
    try {
        Invoke-ExampleMsi $Package rollback /i -Rollback
        Assert-ExampleState 1 $original $file $false
        Invoke-ExampleMsi $Package install /i
        $registered = $Package
        Assert-ExampleState 2 $installed $file $true
        Invoke-ExampleMsi $Package repair /fa
        Assert-ExampleState 3 $installed $file $true
        Invoke-ExampleMsi $Upgrade upgrade /i
        $registered = $Upgrade
        Assert-ExampleState 4 $installed $file $true
    }
    finally {
        if ($registered) { Invoke-ExampleMsi $registered uninstall /x }
    }
    Assert-ExampleState 5 $original $file $false
}

function New-ExamplePackage {
    param([string]$Version, [string]$Package)
    $work = [IO.Path]::ChangeExtension($Package, $null)
    $sources = Join-Path $PSScriptRoot '../../wix'
    & $Wix build "$sources/example.wxs" -acceptEula wix7 -arch $architecture -pdbtype none `
        -intermediatefolder "$work/build" -d "ExampleVersion=$Version" `
        -d "PathGuardHelper=$binary" -o $Package
    if ($LASTEXITCODE -ne 0) { throw 'WiX build failed.' }
    & "$sources/Set-PathGuardPackageCode.ps1" -Path $Package
    & $Wix msi validate -acceptEula wix7 -intermediatefolder "$work/validation" $Package
    if ($LASTEXITCODE -ne 0) { throw 'WiX validation failed.' }
}

$binary = (Get-Item -LiteralPath $Helper).FullName
$architecture = Get-HelperArchitecture $binary
$output = [IO.Path]::GetFullPath($Directory, $PWD.Path)
if ($Smoke) { Assert-DisposableRunner $architecture $output }
New-Item -ItemType Directory -Path $output | Out-Null

$package = Join-Path $output 'example.msi'
$upgrade = Join-Path $output 'upgrade.msi'
New-ExamplePackage '1.0.0' $package
New-ExamplePackage '2.0.0' $upgrade
if ($Smoke) { Test-ExampleLifecycle $package $upgrade }
