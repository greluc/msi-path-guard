# SPDX-License-Identifier: MIT OR Apache-2.0
# SPDX-FileCopyrightText: 2026 the P4KX contributors

<#
.SYNOPSIS
Binds a newly built MSI to its actual PackageCode before validation and signing.
#>
param([Parameter(Mandatory)][string]$Path)

$ErrorActionPreference = 'Stop'
$file = Get-Item -LiteralPath $Path
if ($file.Extension -ine '.msi') { throw 'Expected an unsigned MSI package.' }

$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $summary = $update = $query = $record = $null
try {
    $transact = 1
    $revisionNumber = 9
    $database = $installer.OpenDatabase($file.FullName, $transact)
    $summary = $database.SummaryInformation(0)
    $code = $summary.Property($revisionNumber)
    if ($code -cnotmatch '\A\{[0-9A-Fa-f]{8}(?:-[0-9A-Fa-f]{4}){3}-[0-9A-Fa-f]{12}\}\z' -or
        [guid]$code -eq [guid]::Empty) {
        throw 'Missing or invalid MSI PackageCode.'
    }

    $property = '`Property` = ''PathGuardPackageCode'''
    $sql = 'UPDATE `Property` SET `Value` = ''{0}'' WHERE {1} AND `Value` = ''UNSTAMPED''' -f $code, $property
    $update = $database.OpenView($sql)
    $update.Execute()
    $update.Close()

    $query = $database.OpenView('SELECT `Value` FROM `Property` WHERE ' + $property)
    $query.Execute()
    $record = $query.Fetch()
    if (!$record -or $record.StringData(1) -cne $code) {
        throw 'Missing or inconsistent PathGuardPackageCode property.'
    }
    $query.Close()
    $database.Commit()
}
finally {
    foreach ($object in $record, $query, $update, $summary, $database, $installer) {
        if ($null -ne $object) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($object) }
    }
}
