<#
.SYNOPSIS
Creates a draft GitHub release for runtime assets using gh CLI.

.DESCRIPTION
Validates local runtime ZIPs and metadata, checks for release/tag collisions,
creates a draft release, uploads eight explicit assets, and verifies the
GitHub-side release state. It never publishes the release.

.PARAMETER AssetRoot
Directory containing the six runtime ZIPs, SHA256SUMS, and aggregate manifest.

.PARAMETER Repo
GitHub repository in OWNER/REPO format.

.PARAMETER Tag
Release tag. Defaults to runtime-v1.0.0.

.PARAMETER RuntimeVersion
Runtime version used in local asset names. Defaults to 1.0.0.

.PARAMETER TargetBranch
Branch used when gh creates a missing tag. Defaults to main.

.PARAMETER ValidateOnly
Runs local and GitHub preflight checks without creating a release.

.EXAMPLE
./scripts/create-runtime-v1-draft-release.ps1 -AssetRoot '.\新しいフォルダー\runtime-packages' -ValidateOnly

.EXAMPLE
./scripts/create-runtime-v1-draft-release.ps1 -AssetRoot '.\新しいフォルダー\runtime-packages' -WhatIf
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [Parameter(Mandatory = $true)]
    [string]$AssetRoot,

    [Parameter(Mandatory = $false)]
    [string]$Repo = 'project-AI39/takumi-vid-dl',

    [Parameter(Mandatory = $false)]
    [string]$Tag = 'runtime-v1.0.0',

    [Parameter(Mandatory = $false)]
    [string]$RuntimeVersion = '1.0.0',

    [Parameter(Mandatory = $false)]
    [string]$TargetBranch = 'main',

    [switch]$ValidateOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Get-Sha256 {
    param([string]$Path)

    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-ExpectedAssetNames {
    param([string]$Version)

    return @(
        "runtime-v$Version-windows-x64.zip",
        "runtime-v$Version-windows-arm64.zip",
        "runtime-v$Version-linux-x64.zip",
        "runtime-v$Version-linux-arm64.zip",
        "runtime-v$Version-macos-x64.zip",
        "runtime-v$Version-macos-arm64.zip",
        "runtime-v$Version-SHA256SUMS",
        "runtime-v$Version-manifest.json"
    ) | Sort-Object
}

function Assert-LocalAssets {
    param(
        [Parameter(Mandatory = $true)][string]$Root,
        [Parameter(Mandatory = $true)][string]$Version
    )

    if (-not (Test-Path -LiteralPath $Root -PathType Container)) {
        throw "Asset root does not exist: $Root"
    }

    $expectedNames = @(Get-ExpectedAssetNames -Version $Version)
    $actualNames = @(Get-ChildItem -LiteralPath $Root -File | Select-Object -ExpandProperty Name) | Sort-Object
    if ($null -ne (Compare-Object -ReferenceObject $expectedNames -DifferenceObject $actualNames)) {
        throw 'Asset root file set does not match the expected eight release files.'
    }

    $sumsPath = Join-Path $Root "runtime-v$Version-SHA256SUMS"
    $manifestPath = Join-Path $Root "runtime-v$Version-manifest.json"
    $sumLines = @(Get-Content -LiteralPath $sumsPath | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
    if ($sumLines.Count -ne 6) {
        throw 'SHA256SUMS must contain exactly six ZIP entries.'
    }

    $sumMap = @{}
    foreach ($line in $sumLines) {
        if ($line -notmatch '^([0-9a-fA-F]{64})  (.+)$') {
            throw "Invalid SHA256SUMS line: $line"
        }
        $sumMap[$matches[2]] = $matches[1].ToLowerInvariant()
    }

    $zipNames = @($expectedNames | Where-Object { $_.EndsWith('.zip', [System.StringComparison]::OrdinalIgnoreCase) })
    if ($null -ne (Compare-Object ($zipNames | Sort-Object) (@($sumMap.Keys) | Sort-Object))) {
        throw 'SHA256SUMS ZIP names do not match the expected platform archives.'
    }

    $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if ($manifest.schema_version -ne 1 -or $manifest.runtime_version -ne $Version) {
        throw 'Aggregate manifest schema or runtime version mismatch.'
    }

    $platforms = @('windows-x64', 'windows-arm64', 'linux-x64', 'linux-arm64', 'macos-x64', 'macos-arm64')
    if (@($manifest.platforms.PSObject.Properties).Count -ne 6) {
        throw 'Aggregate manifest must contain six platforms.'
    }

    $records = @()
    foreach ($platform in $platforms) {
        $entry = $manifest.platforms.PSObject.Properties[$platform].Value
        if ($null -eq $entry) {
            throw "Aggregate manifest is missing platform: $platform"
        }

        $expectedArchive = "runtime-v$Version-$platform.zip"
        if ($entry.archive -ne $expectedArchive) {
            throw "Aggregate manifest archive mismatch for $platform"
        }
        if ($entry.tools.node -ne 'v26.13.1' -or $entry.tools.ffmpeg -ne '9.0.2' -or $entry.tools.ffprobe -ne '9.0.2') {
            throw "Aggregate manifest tool version mismatch for $platform"
        }

        $zipPath = Join-Path $Root $expectedArchive
        $actualHash = Get-Sha256 -Path $zipPath
        $actualSize = (Get-Item -LiteralPath $zipPath).Length
        if ($sumMap[$expectedArchive] -ne $actualHash) {
            throw "SHA256SUMS mismatch for $expectedArchive"
        }
        if ($entry.sha256 -ne $actualHash -or $entry.size_bytes -ne $actualSize) {
            throw "Aggregate manifest hash/size mismatch for $expectedArchive"
        }

        $records += [pscustomobject]@{
            Name = $expectedArchive
            Path = $zipPath
            SizeBytes = $actualSize
            SHA256 = $actualHash
        }
    }

    foreach ($metadataName in @("runtime-v$Version-SHA256SUMS", "runtime-v$Version-manifest.json")) {
        $metadataPath = Join-Path $Root $metadataName
        $records += [pscustomobject]@{
            Name = $metadataName
            Path = $metadataPath
            SizeBytes = (Get-Item -LiteralPath $metadataPath).Length
            SHA256 = Get-Sha256 -Path $metadataPath
        }
    }

    return @($records | Sort-Object Name)
}

function Assert-GhAuthentication {
    param([string]$Repository)

    $output = (& gh auth status 2>&1 | Out-String)
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        throw "gh is not authenticated: $output"
    }
    if ($output -notmatch 'github\.com' -or $output -notmatch "'repo'") {
        throw "gh authentication does not include the required GitHub repo scope: $output"
    }

    return $output.Trim()
}

function Test-RemoteTagExists {
    param(
        [string]$Repository,
        [string]$ReleaseTag
    )

    $repositoryUrl = "https://github.com/$Repository.git"
    $output = (& git ls-remote --tags $repositoryUrl "refs/tags/$ReleaseTag" "refs/tags/$ReleaseTag^{}" 2>&1 | Out-String)
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        throw "Unable to check remote tags: $output"
    }

    return -not [string]::IsNullOrWhiteSpace($output)
}

function Test-ReleaseExists {
    param(
        [string]$Repository,
        [string]$ReleaseTag
    )

    $output = (& gh release list --repo $Repository --limit 100 --json tagName 2>&1)
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        $details = $output -join [System.Environment]::NewLine
        throw "Unable to list GitHub releases: $details"
    }

    $releases = (($output -join "`n") | ConvertFrom-Json)
    return @($releases | Where-Object { $_.tagName -eq $ReleaseTag }).Count -gt 0
}

function Assert-NoReleaseCollision {
    param(
        [string]$Repository,
        [string]$ReleaseTag
    )

    if (Test-ReleaseExists -Repository $Repository -ReleaseTag $ReleaseTag) {
        throw "Release already exists; refusing to overwrite: $Repository $ReleaseTag"
    }
    if (Test-RemoteTagExists -Repository $Repository -ReleaseTag $ReleaseTag) {
        throw "Remote tag already exists; refusing to reuse or overwrite: $Repository $ReleaseTag"
    }
}

function New-DraftRelease {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param(
        [Parameter(Mandatory = $true)][object[]]$Assets,
        [Parameter(Mandatory = $true)][string]$Repository,
        [Parameter(Mandatory = $true)][string]$ReleaseTag,
        [Parameter(Mandatory = $true)][string]$Version,
        [Parameter(Mandatory = $true)][string]$Branch
    )

    $notes = @"
Runtime v$Version draft release.

Contents:
- Node.js v26.13.1
- FFmpeg / ffprobe 9.0.2
- Windows x64 / ARM64
- Linux x64 / ARM64
- macOS x64 / ARM64
- Six runtime ZIP archives
- SHA256SUMS
- Aggregate manifest

This release is a draft for license review and native-platform testing. It has not been published.
"@

    $createArgs = @('release', 'create', $ReleaseTag)
    foreach ($asset in $Assets) {
        $createArgs += $asset.Path
    }
    $createArgs += @(
        '--repo', $Repository,
        '--title', "Runtime v$Version",
        '--notes', $notes,
        '--target', $Branch,
        '--draft'
    )

    $displayCommand = 'gh ' + (($createArgs | ForEach-Object { "'$_'" }) -join ' ')
    if (-not $PSCmdlet.ShouldProcess("$Repository release $ReleaseTag", 'Create draft release and upload 8 assets')) {
        return [pscustomobject]@{
            WhatIf = $true
            Command = $displayCommand
        }
    }

    $output = (& gh @createArgs 2>&1)
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        $details = $output -join [System.Environment]::NewLine
        try {
            $draftJson = (& gh release view $ReleaseTag --repo $Repository --json url,isDraft 2>&1 | Out-String)
            if ($LASTEXITCODE -eq 0) {
                $draft = $draftJson | ConvertFrom-Json
                if ($draft.isDraft) {
                    $details += [System.Environment]::NewLine + "Partial draft may remain: $($draft.url)"
                }
            }
        }
        catch {
            # Preserve the original creation error.
        }
        throw "gh release create failed: $details"
    }

    return [pscustomobject]@{
        WhatIf = $false
        Command = $displayCommand
        Output = ($output -join [System.Environment]::NewLine).Trim()
    }
}

function Assert-ReleaseState {
    param(
        [Parameter(Mandatory = $true)][object[]]$Assets,
        [Parameter(Mandatory = $true)][string]$Repository,
        [Parameter(Mandatory = $true)][string]$ReleaseTag
    )

    $output = (& gh release view $ReleaseTag --repo $Repository --json isDraft,tagName,assets,url 2>&1)
    $exitCode = $LASTEXITCODE
    if ($exitCode -ne 0) {
        $details = $output -join [System.Environment]::NewLine
        throw "Unable to read GitHub release: $details"
    }

    $release = (($output -join "`n") | ConvertFrom-Json)
    if (-not $release.isDraft) {
        throw "Release is not a draft: $Repository $ReleaseTag"
    }
    if ($release.tagName -ne $ReleaseTag) {
        throw "Release tag mismatch: expected $ReleaseTag, got $($release.tagName)"
    }
    if (@($release.assets).Count -ne $Assets.Count) {
        throw "Release asset count mismatch: expected $($Assets.Count), got $(@($release.assets).Count)"
    }

    $expectedMap = @{}
    foreach ($asset in $Assets) {
        $expectedMap[$asset.Name] = $asset
    }

    $actualNames = @($release.assets | ForEach-Object { $_.name }) | Sort-Object
    $expectedNames = @($expectedMap.Keys) | Sort-Object
    if ($null -ne (Compare-Object -ReferenceObject $expectedNames -DifferenceObject $actualNames)) {
        throw 'Release asset names do not match the local eight files.'
    }

    $digestMatches = 0
    foreach ($actual in $release.assets) {
        $expected = $expectedMap[$actual.name]
        if ($actual.size -ne $expected.SizeBytes) {
            throw "Release asset size mismatch: $($actual.name)"
        }
        if (-not [string]::IsNullOrWhiteSpace($actual.digest)) {
            $expectedDigest = 'sha256:' + $expected.SHA256
            if ($actual.digest -ne $expectedDigest) {
                throw "Release asset digest mismatch: $($actual.name)"
            }
            $digestMatches++
        }
    }

    return [pscustomobject]@{
        Url = $release.url
        IsDraft = $release.isDraft
        TagName = $release.tagName
        AssetCount = @($release.assets).Count
        AssetNamesMatch = $true
        AssetSizesMatch = $true
        DigestMatches = $digestMatches
        Valid = $true
    }
}

if ($MyInvocation.InvocationName -ne '.') {
    $resolvedAssetRoot = (Resolve-Path -LiteralPath $AssetRoot).Path
$assets = @(Assert-LocalAssets -Root $resolvedAssetRoot -Version $RuntimeVersion)
$authStatus = Assert-GhAuthentication -Repository $Repo
Assert-NoReleaseCollision -Repository $Repo -ReleaseTag $Tag

if ($ValidateOnly) {
    [pscustomobject]@{
        AssetRoot = $resolvedAssetRoot
        RuntimeVersion = $RuntimeVersion
        AssetCount = $assets.Count
        LocalValidation = 'passed'
        GitHubAuthentication = 'passed'
        Repo = $Repo
        Tag = $Tag
        ReleaseCollision = 'none'
        RemoteTagCollision = 'none'
    } | ConvertTo-Json -Depth 3
    return
}

$release = New-DraftRelease -Assets $assets -Repository $Repo -ReleaseTag $Tag -Version $RuntimeVersion -Branch $TargetBranch

if ($release.WhatIf) {
    $release | ConvertTo-Json -Depth 3
    return
}

$verification = Assert-ReleaseState -Assets $assets -Repository $Repo -ReleaseTag $Tag

[pscustomobject]@{
    Repo = $Repo
    Tag = $Tag
    Draft = $verification.IsDraft
    AssetCount = $verification.AssetCount
    ReleaseUrl = $verification.Url
    AssetNamesMatch = $verification.AssetNamesMatch
    AssetSizesMatch = $verification.AssetSizesMatch
    DigestMatches = $verification.DigestMatches
} | ConvertTo-Json -Depth 3
}
