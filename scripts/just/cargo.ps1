$ErrorActionPreference = "Stop"

$CargoArgs = @($args)
$cargoConfig = @()
$restoreCargoLock = $false
$cargoLockSnapshot = $null
$bbrsRoot = $null
$crates = @()

function Invoke-Native {
    param(
        [Parameter(Mandatory = $true)]
        [string] $Command,
        [string[]] $Arguments = @()
    )

    & $Command @Arguments
    if ($LASTEXITCODE -ne 0) {
        $script:status = $LASTEXITCODE
        exit $LASTEXITCODE
    }
}

function Test-GitDiffClean {
    param([string[]] $Arguments)

    & git @Arguments | Out-Null
    return $LASTEXITCODE -eq 0
}

function Resolve-LocalPath {
    param([string] $Path)

    return [System.IO.Path]::GetFullPath($Path).TrimEnd([System.IO.Path]::DirectorySeparatorChar, [System.IO.Path]::AltDirectorySeparatorChar)
}

function Test-BbrsPatch {
    $metadataJson = & cargo @cargoConfig metadata --format-version 1
    if ($LASTEXITCODE -ne 0) {
        $script:status = $LASTEXITCODE
        exit $LASTEXITCODE
    }
    $metadata = $metadataJson | ConvertFrom-Json

    foreach ($crate in $crates) {
        $expectedPath = Resolve-LocalPath (Join-Path $bbrsRoot "crates/$crate")
        $package = $metadata.packages | Where-Object { $_.name -eq $crate } | Select-Object -First 1
        $actualPath = if ($null -eq $package) {
            "package not found"
        } else {
            Resolve-LocalPath (Split-Path -Parent $package.manifest_path)
        }

        if ($actualPath -ne $expectedPath) {
            Write-Error "BBRS patch was not used for $crate.`n  resolved: $actualPath`n  expected: $expectedPath"
            $script:status = 1
            exit 1
        }
    }
}

$status = 0
try {
    if (-not [string]::IsNullOrWhiteSpace($env:BBRS)) {
        if (-not (Test-Path -LiteralPath $env:BBRS -PathType Container)) {
            Write-Error "BBRS does not exist or is not a directory: $env:BBRS"
            exit 1
        }

        $bbrsRoot = (Resolve-Path -LiteralPath $env:BBRS).ProviderPath
        $crates = @(
            "bbrs-agent",
            "bbrs-compact",
            "bbrs-config",
            "bbrs-mcp",
            "bbrs-memory",
            "bbrs-process",
            "bbrs-protocol",
            "bbrs-providers",
            "bbrs-skills",
            "bbrs-tools",
            "bbrs-types"
        )

        foreach ($crate in $crates) {
            $crateDir = Join-Path $bbrsRoot "crates/$crate"
            $manifest = Join-Path $crateDir "Cargo.toml"
            if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) {
                Write-Error "BBRS is missing ${crate}: $manifest"
                exit 1
            }

            $tomlPath = $crateDir.Replace("\", "/").Replace('"', '\"')
            $cargoConfig += @("--config", "patch.'https://github.com/imagist13/bbrs.git'.$crate.path = `"`"$tomlPath`"`"")
        }

        [Console]::Error.WriteLine("Using local bbrs SDK: $bbrsRoot")

        if (Test-Path -LiteralPath "Cargo.lock" -PathType Leaf) {
            $cargoLockSnapshot = [System.IO.Path]::GetTempFileName()
            Copy-Item -LiteralPath "Cargo.lock" -Destination $cargoLockSnapshot -Force

            $worktreeClean = Test-GitDiffClean @("diff", "--quiet", "--", "Cargo.lock")
            $indexClean = Test-GitDiffClean @("diff", "--cached", "--quiet", "--", "Cargo.lock")
            if ($worktreeClean -and $indexClean) {
                $restoreCargoLock = $true
            } else {
                [Console]::Error.WriteLine("Cargo.lock already has changes; leaving successful BBRS lockfile updates in place.")
            }
        }

        [Console]::Error.WriteLine("Resolving Cargo.lock against local bbrs SDK")
        $updateArgs = @($cargoConfig) + @(
            "update",
            "-p", "bbrs-agent",
            "-p", "bbrs-compact",
            "-p", "bbrs-config",
            "-p", "bbrs-mcp",
            "-p", "bbrs-memory",
            "-p", "bbrs-process",
            "-p", "bbrs-protocol",
            "-p", "bbrs-providers",
            "-p", "bbrs-skills",
            "-p", "bbrs-tools",
            "-p", "bbrs-types"
        )
        Invoke-Native "cargo" $updateArgs
        Test-BbrsPatch
    }

    & cargo @cargoConfig @CargoArgs
    $status = $LASTEXITCODE
} finally {
    if ($null -ne $cargoLockSnapshot -and (Test-Path -LiteralPath $cargoLockSnapshot -PathType Leaf)) {
        if ($restoreCargoLock -or $status -ne 0) {
            Copy-Item -LiteralPath $cargoLockSnapshot -Destination "Cargo.lock" -Force
        }
        Remove-Item -LiteralPath $cargoLockSnapshot -Force
    }
}

exit $status
