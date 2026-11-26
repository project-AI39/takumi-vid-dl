<#
.SYNOPSIS
Packages verified runtime staging directories into release ZIP files.

.DESCRIPTION
Creates one runtime-v<version>-<platform>.zip per supported platform,
preserves Unix executable modes, and generates SHA256SUMS plus an aggregate
manifest. The staging directories and source archives are never modified.

.PARAMETER StagingRoot
Directory containing windows-x64, windows-arm64, linux-x64, linux-arm64,
macos-x64, and macos-arm64 staging folders.

.PARAMETER OutputRoot
Directory where ZIP files and release metadata are written. Defaults to the
staging root.

.PARAMETER RuntimeVersion
Runtime schema/version used in output names and metadata. Defaults to 1.0.0.

.PARAMETER ValidateOnly
Validates staging and exits without creating ZIP files.

.EXAMPLE
./scripts/package-runtime-v1.ps1 -StagingRoot 'D:\mycode\takumi-vid-dl\新しいフォルダー\runtime-packages'

.EXAMPLE
./scripts/package-runtime-v1.ps1 -StagingRoot '.\runtime-packages' -RuntimeVersion '1.0.0' -ValidateOnly
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$StagingRoot,

    [Parameter(Mandatory = $false)]
    [string]$OutputRoot,

    [Parameter(Mandatory = $false)]
    [string]$RuntimeVersion = '1.0.0',

    [switch]$ValidateOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.IO.Compression

$script:Platforms = @(
    'windows-x64',
    'windows-arm64',
    'linux-x64',
    'linux-arm64',
    'macos-x64',
    'macos-arm64'
)

function Get-Sha256 {
    param([string]$Path)

    $hash = Get-FileHash -LiteralPath $Path -Algorithm SHA256
    return $hash.Hash.ToLowerInvariant()
}

function Assert-Staging {
    param([string]$Root)

    if (-not (Test-Path -LiteralPath $Root -PathType Container)) {
        throw "Staging root does not exist: $Root"
    }

    $rootItem = Get-Item -LiteralPath $Root
    $results = @()

    foreach ($platform in $script:Platforms) {
        $platformRoot = Join-Path $Root $platform
        $runtimeRoot = Join-Path $platformRoot 'runtime'
        if (-not (Test-Path -LiteralPath $runtimeRoot -PathType Container)) {
            throw "Missing runtime directory for $platform : $runtimeRoot"
        }

        $isWindowsPlatform = $platform.StartsWith('windows-', [System.StringComparison]::OrdinalIgnoreCase)
        $ext = if ($isWindowsPlatform) { '.exe' } else { '' }
        $expectedRelative = @(
            'manifest.json',
            'node/LICENSE',
            "node/node$ext",
            "ffmpeg/ffmpeg$ext",
            "ffmpeg/ffprobe$ext",
            'ffmpeg/LICENSE.txt',
            'ffmpeg/SOURCE.md',
            'ffmpeg/THIRD_PARTY_NOTICES.txt'
        ) | Sort-Object

        $allItems = @(Get-ChildItem -LiteralPath $runtimeRoot -Recurse -Force)
        $reparse = @($allItems | Where-Object { $_.Attributes -band [System.IO.FileAttributes]::ReparsePoint })
        if ($reparse.Count -ne 0) {
            throw "Reparse point found in $platform staging"
        }

        $files = @($allItems | Where-Object { -not $_.PSIsContainer })
        $actualRelative = @($files | ForEach-Object {
            $_.FullName.Substring($runtimeRoot.Length + 1).Replace('\', '/')
        }) | Sort-Object
        $fileHashes = @{}
        foreach ($file in $files) {
            $relative = $file.FullName.Substring($runtimeRoot.Length + 1).Replace('\', '/')
            $fileHashes[$relative] = Get-Sha256 -Path $file.FullName
        }

        $diff = Compare-Object -ReferenceObject $expectedRelative -DifferenceObject $actualRelative
        if ($null -ne $diff) {
            throw "Staging file allowlist mismatch for $platform"
        }

        $manifestPath = Join-Path $runtimeRoot 'manifest.json'
        $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
        if ($manifest.schema_version -ne 1) {
            throw "Unsupported manifest schema for $platform"
        }
        if ($manifest.runtime_version -ne $RuntimeVersion) {
            throw "Runtime version mismatch for $platform : $($manifest.runtime_version)"
        }
        if ($manifest.platform -ne $platform) {
            throw "Manifest platform mismatch for $platform"
        }

        foreach ($toolName in @('node', 'ffmpeg', 'ffprobe')) {
            $tool = $manifest.tools.$toolName
            $expectedVersion = if ($toolName -eq 'node') { 'v26.13.1' } else { '9.0.2' }
            if ($tool.version -ne $expectedVersion) {
                throw "Tool version mismatch for $platform/$toolName : $($tool.version)"
            }
            if ([string]::IsNullOrWhiteSpace($tool.source_url) -or -not $tool.source_url.StartsWith('https://', [System.StringComparison]::OrdinalIgnoreCase)) {
                throw "Invalid source URL for $platform/$toolName"
            }
            if ($tool.source_sha256 -notmatch '^[0-9a-fA-F]{64}$') {
                throw "Invalid source SHA-256 for $platform/$toolName"
            }
            if ([string]::IsNullOrWhiteSpace($tool.license)) {
                throw "Missing license metadata for $platform/$toolName"
            }

            $binaryPath = Join-Path $runtimeRoot $tool.path
            if (-not (Test-Path -LiteralPath $binaryPath -PathType Leaf)) {
                throw "Missing binary for $platform/$toolName : $($tool.path)"
            }
            $actualHash = Get-Sha256 -Path $binaryPath
            if ($actualHash -ne $tool.binary_sha256.ToLowerInvariant()) {
                throw "Binary hash mismatch for $platform/$toolName"
            }

            if (-not $isWindowsPlatform -and $tool.unix_mode -ne '0755') {
                throw "Unix mode metadata missing for $platform/$toolName"
            }
        }

        foreach ($required in @('node/LICENSE', 'ffmpeg/LICENSE.txt', 'ffmpeg/SOURCE.md', 'ffmpeg/THIRD_PARTY_NOTICES.txt')) {
            $requiredPath = Join-Path $runtimeRoot $required
            if (-not (Test-Path -LiteralPath $requiredPath -PathType Leaf)) {
                throw "Missing required license/source file for $platform : $required"
            }
        }

        $results += [pscustomobject]@{
            Platform = $platform
            PlatformRoot = $platformRoot
            RuntimeRoot = $runtimeRoot
            Manifest = $manifest
            ExpectedRelative = @($expectedRelative)
            Files = @($files | Sort-Object FullName)
            FileHashes = $fileHashes
        }
    }

    return $results
}

function New-RuntimeZip {
    param(
        [Parameter(Mandatory = $true)]
        [pscustomobject]$PlatformInfo,

        [Parameter(Mandatory = $true)]
        [string]$DestinationPath
    )

    $destinationDir = Split-Path -Parent $DestinationPath
    if (-not (Test-Path -LiteralPath $destinationDir -PathType Container)) {
        New-Item -ItemType Directory -Path $destinationDir -Force | Out-Null
    }

    $fixedTime = [System.DateTimeOffset]::new(2026, 1, 1, 0, 0, 0, [System.TimeSpan]::Zero)
    $isWindowsPlatform = $PlatformInfo.Platform.StartsWith('windows-', [System.StringComparison]::OrdinalIgnoreCase)
    $unixExecutables = @(
        'node/node',
        'ffmpeg/ffmpeg',
        'ffmpeg/ffprobe'
    )

    $fileStream = [System.IO.File]::Open($DestinationPath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::None)
    try {
        $archive = [System.IO.Compression.ZipArchive]::new($fileStream, [System.IO.Compression.ZipArchiveMode]::Create, $true)
        try {
            foreach ($relative in $PlatformInfo.ExpectedRelative) {
                $sourcePath = Join-Path $PlatformInfo.RuntimeRoot $relative
                if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
                    throw "Staging file disappeared before ZIP creation: $sourcePath"
                }

                $entryName = 'runtime/' + $relative
                $entry = $archive.CreateEntry($entryName, [System.IO.Compression.CompressionLevel]::Fastest)
                $entry.LastWriteTime = $fixedTime

                if ($isWindowsPlatform) {
                    $entry.ExternalAttributes = 0x20
                }
                else {
                    $mode = if ($unixExecutables -contains $relative) { 0x81ED } else { 0x81A4 }
                    $rawAttributes = ([uint32]$mode -shl 16) -bor 0x20
                    $entry.ExternalAttributes = [System.BitConverter]::ToInt32([System.BitConverter]::GetBytes($rawAttributes), 0)
                }

                $input = [System.IO.File]::OpenRead($sourcePath)
                $output = $entry.Open()
                try {
                    $input.CopyTo($output)
                }
                finally {
                    $output.Dispose()
                    $input.Dispose()
                }
            }
        }
        finally {
            $archive.Dispose()
        }
    }
    finally {
        $fileStream.Dispose()
    }

    return Get-Item -LiteralPath $DestinationPath
}

function Get-StreamHash {
    param([System.IO.Stream]$Stream)

    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $hash = $sha.ComputeHash($Stream)
        return ([System.BitConverter]::ToString($hash)).Replace('-', '').ToLowerInvariant()
    }
    finally {
        $sha.Dispose()
    }
}

function Test-RuntimeZip {
    param(
        [Parameter(Mandatory = $true)]
        [pscustomobject]$PlatformInfo,

        [Parameter(Mandatory = $true)]
        [string]$ZipPath
    )

    $expectedNames = @($PlatformInfo.ExpectedRelative | ForEach-Object { 'runtime/' + $_ }) | Sort-Object
    $fixedTime = [System.DateTimeOffset]::new(2026, 1, 1, 0, 0, 0, [System.TimeSpan]::Zero)
    $isWindowsPlatform = $PlatformInfo.Platform.StartsWith('windows-', [System.StringComparison]::OrdinalIgnoreCase)
    $unixExecutables = @('node/node', 'ffmpeg/ffmpeg', 'ffmpeg/ffprobe')

    $zip = [System.IO.Compression.ZipFile]::OpenRead($ZipPath)
    try {
        $entries = @($zip.Entries)
        if ($entries.Count -ne $expectedNames.Count) {
            throw "ZIP entry count mismatch for $($PlatformInfo.Platform): $($entries.Count)"
        }

        $actualNames = @($entries | ForEach-Object { $_.FullName }) | Sort-Object
        if ($null -ne (Compare-Object -ReferenceObject $expectedNames -DifferenceObject $actualNames)) {
            throw "ZIP entry path mismatch for $($PlatformInfo.Platform)"
        }

        foreach ($entry in $entries) {
            $entryTime = $entry.LastWriteTime
            if ($entryTime.Year -ne 2026 -or $entryTime.Month -ne 1 -or $entryTime.Day -ne 1 -or $entryTime.Hour -ne 0 -or $entryTime.Minute -ne 0 -or $entryTime.Second -ne 0) {
                throw "ZIP timestamp mismatch for $($PlatformInfo.Platform)/$($entry.FullName)"
            }

            $relative = $entry.FullName.Substring('runtime/'.Length)
            $entryStream = $entry.Open()
            try {
                $entryHash = Get-StreamHash -Stream $entryStream
            }
            finally {
                $entryStream.Dispose()
            }

            $expectedHash = $PlatformInfo.FileHashes[$relative]
            if ($entryHash -ne $expectedHash) {
                throw "ZIP content hash mismatch for $($PlatformInfo.Platform)/$relative"
            }

            if (-not $isWindowsPlatform) {
                $rawAttributes = [System.BitConverter]::ToUInt32([System.BitConverter]::GetBytes($entry.ExternalAttributes), 0)
                $mode = ($rawAttributes -shr 16) -band 0xFFFF
                $expectedMode = if ($unixExecutables -contains $relative) { 0x81ED } else { 0x81A4 }
                if ($mode -ne $expectedMode) {
                    throw "ZIP Unix mode mismatch for $($PlatformInfo.Platform)/$relative"
                }
            }
        }
    }
    finally {
        $zip.Dispose()
    }

    return [pscustomobject]@{
        Platform = $PlatformInfo.Platform
        ZipPath = $ZipPath
        Entries = $expectedNames.Count
        Valid = $true
    }
}

function New-Sha256SumsContent {
    param([Parameter(Mandatory = $true)][object[]]$Records)

    return @($Records | Sort-Object FileName | ForEach-Object {
        "$($_.SHA256)  $($_.FileName)"
    })
}

function New-AggregateManifest {
    param(
        [Parameter(Mandatory = $true)][object[]]$Records,
        [Parameter(Mandatory = $true)][string]$Version
    )

    $platforms = [ordered]@{}
    foreach ($record in ($Records | Sort-Object Platform)) {
        $platforms[$record.Platform] = [ordered]@{
            archive = $record.FileName
            size_bytes = $record.SizeBytes
            sha256 = $record.SHA256
            runtime_manifest_sha256 = $record.RuntimeManifestSHA256
            tools = $record.Tools
        }
    }

    return [pscustomobject]@{
        schema_version = 1
        runtime_version = $Version
        created_at_utc = [System.DateTime]::UtcNow.ToString('O')
        platforms = $platforms
    }
}

function Test-ReleaseMetadata {
    param(
        [Parameter(Mandatory = $true)][string]$SumsPath,
        [Parameter(Mandatory = $true)][string]$ManifestPath,
        [Parameter(Mandatory = $true)][object[]]$Records,
        [Parameter(Mandatory = $true)][string]$Version
    )

    $sumLines = @(Get-Content -LiteralPath $SumsPath | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
    if ($sumLines.Count -ne $Records.Count) {
        throw 'SHA256SUMS line count mismatch'
    }

    $sumMap = @{}
    foreach ($line in $sumLines) {
        if ($line -notmatch '^([0-9a-fA-F]{64})  (.+)$') {
            throw "Invalid SHA256SUMS line: $line"
        }
        $sumMap[$matches[2]] = $matches[1].ToLowerInvariant()
    }

    $manifest = Get-Content -LiteralPath $ManifestPath -Raw | ConvertFrom-Json
    if ($manifest.schema_version -ne 1 -or $manifest.runtime_version -ne $Version) {
        throw 'Aggregate manifest metadata mismatch'
    }
    if (@($manifest.platforms.PSObject.Properties).Count -ne $Records.Count) {
        throw 'Aggregate manifest platform count mismatch'
    }

    foreach ($record in $Records) {
        $zipHash = Get-Sha256 -Path $record.ArchivePath
        $zipSize = (Get-Item -LiteralPath $record.ArchivePath).Length
        if ($zipHash -ne $record.SHA256 -or $zipSize -ne $record.SizeBytes) {
            throw "ZIP hash/size mismatch for $($record.Platform)"
        }
        if ($sumMap[$record.FileName] -ne $zipHash) {
            throw "SHA256SUMS mismatch for $($record.FileName)"
        }

        $entry = $manifest.platforms.$($record.Platform)
        if ($entry.archive -ne $record.FileName -or $entry.size_bytes -ne $zipSize -or $entry.sha256 -ne $zipHash -or $entry.runtime_manifest_sha256 -ne $record.RuntimeManifestSHA256) {
            throw "Aggregate manifest mismatch for $($record.Platform)"
        }
        if ($entry.tools.node -ne $record.Tools.node -or $entry.tools.ffmpeg -ne $record.Tools.ffmpeg -or $entry.tools.ffprobe -ne $record.Tools.ffprobe) {
            throw "Aggregate tool version mismatch for $($record.Platform)"
        }
    }

    return [pscustomobject]@{
        SumsLines = $sumLines.Count
        Platforms = $Records.Count
        Valid = $true
    }
}

function Test-WindowsX64Zip {
    param(
        [Parameter(Mandatory = $true)][string]$ZipPath,
        [Parameter(Mandatory = $true)][string]$ExpectedNodeVersion,
        [Parameter(Mandatory = $true)][string]$ExpectedFfmpegVersion
    )

    $tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('runtime-smoke-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tempRoot | Out-Null
    try {
        [System.IO.Compression.ZipFile]::ExtractToDirectory($ZipPath, $tempRoot)
        $runtimeRoot = Join-Path $tempRoot 'runtime'
        $nodeOutput = & (Join-Path $runtimeRoot 'node\node.exe') --version
        $nodeExit = $LASTEXITCODE
        $ffmpegOutput = & (Join-Path $runtimeRoot 'ffmpeg\ffmpeg.exe') -version
        $ffmpegExit = $LASTEXITCODE
        $ffprobeOutput = & (Join-Path $runtimeRoot 'ffmpeg\ffprobe.exe') -version
        $ffprobeExit = $LASTEXITCODE

        if ($nodeExit -ne 0 -or $nodeOutput -ne $ExpectedNodeVersion) {
            throw "Node.js smoke test failed: $nodeOutput"
        }
        if ($ffmpegExit -ne 0 -or $ffmpegOutput[0] -notmatch [regex]::Escape($ExpectedFfmpegVersion)) {
            throw "FFmpeg smoke test failed: $($ffmpegOutput[0])"
        }
        if ($ffprobeExit -ne 0 -or $ffprobeOutput[0] -notmatch [regex]::Escape($ExpectedFfmpegVersion)) {
            throw "FFprobe smoke test failed: $($ffprobeOutput[0])"
        }

        return [pscustomobject]@{
            Node = $nodeOutput
            Ffmpeg = $ffmpegOutput[0]
            Ffprobe = $ffprobeOutput[0]
            Valid = $true
        }
    }
    finally {
        if (Test-Path -LiteralPath $tempRoot) {
            Remove-Item -LiteralPath $tempRoot -Recurse -Force
        }
    }
}

function Move-Atomic {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Source,

        [Parameter(Mandatory = $true)]
        [string]$Destination
    )

    $destinationDir = Split-Path -Parent $Destination
    if (-not (Test-Path -LiteralPath $destinationDir -PathType Container)) {
        New-Item -ItemType Directory -Path $destinationDir -Force | Out-Null
    }

    $stagingDestination = $Destination + '.tmp'
    if (Test-Path -LiteralPath $stagingDestination) {
        Remove-Item -LiteralPath $stagingDestination -Force
    }

    Move-Item -LiteralPath $Source -Destination $stagingDestination -Force
    Move-Item -LiteralPath $stagingDestination -Destination $Destination -Force
}

function Invoke-TempArtifactTransaction {
    param(
        [Parameter(Mandatory = $true)]
        [string]$OutputRoot,

        [Parameter(Mandatory = $true)]
        [scriptblock]$Action
    )

    if (-not (Test-Path -LiteralPath $OutputRoot -PathType Container)) {
        New-Item -ItemType Directory -Path $OutputRoot -Force | Out-Null
    }

    $tempRoot = Join-Path $OutputRoot ('.runtime-package-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tempRoot | Out-Null
    try {
        & $Action $tempRoot
    }
    finally {
        if (Test-Path -LiteralPath $tempRoot) {
            Remove-Item -LiteralPath $tempRoot -Recurse -Force
        }
    }
}

if ($MyInvocation.InvocationName -ne '.') {
    $resolvedStagingRoot = (Resolve-Path -LiteralPath $StagingRoot).Path
    if ([string]::IsNullOrWhiteSpace($OutputRoot)) {
        $OutputRoot = $resolvedStagingRoot
    }
    $resolvedOutputRoot = (Resolve-Path -LiteralPath $OutputRoot).Path

    $staging = @(Assert-Staging -Root $resolvedStagingRoot)

    if ($ValidateOnly) {
        $staging | ForEach-Object {
            [pscustomobject]@{
                Platform = $_.Platform
                Files = $_.ExpectedRelative.Count
                RuntimeVersion = $_.Manifest.runtime_version
                Valid = $true
            }
        } | ConvertTo-Json -Depth 4
        return
    }

    Invoke-TempArtifactTransaction -OutputRoot $resolvedOutputRoot -Action {
        param($workRoot)

        $records = @()
        foreach ($platformInfo in $staging) {
            $fileName = "runtime-v$RuntimeVersion-$($platformInfo.Platform).zip"
            $tempZip = Join-Path $workRoot ($fileName + '.tmp')

            New-RuntimeZip -PlatformInfo $platformInfo -DestinationPath $tempZip | Out-Null
            Test-RuntimeZip -PlatformInfo $platformInfo -ZipPath $tempZip | Out-Null

            $runtimeManifestPath = Join-Path $platformInfo.RuntimeRoot 'manifest.json'
            $records += [pscustomobject]@{
                Platform = $platformInfo.Platform
                FileName = $fileName
                ArchivePath = $tempZip
                SizeBytes = (Get-Item -LiteralPath $tempZip).Length
                SHA256 = Get-Sha256 -Path $tempZip
                RuntimeManifestSHA256 = Get-Sha256 -Path $runtimeManifestPath
                Tools = [ordered]@{
                    node = $platformInfo.Manifest.tools.node.version
                    ffmpeg = $platformInfo.Manifest.tools.ffmpeg.version
                    ffprobe = $platformInfo.Manifest.tools.ffprobe.version
                }
            }
        }

        $sumsFileName = "runtime-v$RuntimeVersion-SHA256SUMS"
        $manifestFileName = "runtime-v$RuntimeVersion-manifest.json"
        $tempSums = Join-Path $workRoot ($sumsFileName + '.tmp')
        $tempManifest = Join-Path $workRoot ($manifestFileName + '.tmp')

        $sumsLines = New-Sha256SumsContent -Records $records
        [System.IO.File]::WriteAllText($tempSums, (($sumsLines -join "`n") + "`n"), [System.Text.UTF8Encoding]::new($false))

        $aggregateManifest = New-AggregateManifest -Records $records -Version $RuntimeVersion
        $aggregateManifest | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $tempManifest -Encoding utf8NoBOM

        Test-ReleaseMetadata -SumsPath $tempSums -ManifestPath $tempManifest -Records $records -Version $RuntimeVersion | Out-Null

        $windowsX64 = $records | Where-Object { $_.Platform -eq 'windows-x64' } | Select-Object -First 1
        Test-WindowsX64Zip -ZipPath $windowsX64.ArchivePath -ExpectedNodeVersion 'v26.13.1' -ExpectedFfmpegVersion '9.0.2' | Out-Null

        foreach ($record in $records) {
            Move-Atomic -Source $record.ArchivePath -Destination (Join-Path $resolvedOutputRoot $record.FileName)
        }
        Move-Atomic -Source $tempSums -Destination (Join-Path $resolvedOutputRoot $sumsFileName)
        Move-Atomic -Source $tempManifest -Destination (Join-Path $resolvedOutputRoot $manifestFileName)

        [pscustomobject]@{
            RuntimeVersion = $RuntimeVersion
            OutputRoot = $resolvedOutputRoot
            Archives = @($records | ForEach-Object {
                [pscustomobject]@{
                    Platform = $_.Platform
                    File = $_.FileName
                    Bytes = $_.SizeBytes
                    SHA256 = $_.SHA256
                }
            })
            SHA256SUMS = $sumsFileName
            AggregateManifest = $manifestFileName
            WindowsX64SmokeTest = 'passed'
        } | ConvertTo-Json -Depth 6
    }
}
