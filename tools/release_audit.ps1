param(
    [switch]$IncludeBundled,
    [switch]$IncludeTopLevelPackage,
    [switch]$Offline
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$script:Failures = @()
$metadataText = & cargo metadata --no-deps --format-version 1
if ($LASTEXITCODE -ne 0) { throw "Cannot read workspace package versions." }
$metadata = $metadataText | ConvertFrom-Json
$sysPackage = $metadata.packages | Where-Object name -EQ "ocio-sys"
$wrapperPackage = $metadata.packages | Where-Object name -EQ "ocio-rs"
if (-not $sysPackage -or -not $wrapperPackage -or $sysPackage.version -ne $wrapperPackage.version) {
    throw "ocio-rs and ocio-sys must have matching release versions."
}

function Invoke-Check {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Name,
        [Parameter(Mandatory = $true)]
        [string[]]$Arguments,
        [string]$WorkingDirectory = $repoRoot,
        [hashtable]$Environment = @{}
    )

    Write-Host ""
    Write-Host "==> $Name"
    Write-Host "    cargo $($Arguments -join ' ')"

    $stdoutPath = [System.IO.Path]::GetTempFileName()
    $stderrPath = [System.IO.Path]::GetTempFileName()
    try {
        $startProcessParams = @{
            FilePath = "cargo"
            ArgumentList = $Arguments
            WorkingDirectory = $WorkingDirectory
            NoNewWindow = $true
            Wait = $true
            PassThru = $true
            RedirectStandardOutput = $stdoutPath
            RedirectStandardError = $stderrPath
        }
        if ($Environment.Count -gt 0) {
            $startProcessParams["Environment"] = $Environment
        }

        $process = Start-Process @startProcessParams
        $exitCode = $process.ExitCode
        $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
        $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
        $text = @($stdout, $stderr) -join ""
    }
    finally {
        Remove-Item -LiteralPath $stdoutPath -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $stderrPath -ErrorAction SilentlyContinue
    }
    $text = $text.TrimEnd()

    if ($text) {
        Write-Host $text
    }

    if ($exitCode -eq 0) {
        Write-Host "    PASS" -ForegroundColor Green
        return
    }

    $script:Failures += "$Name failed."
    Write-Host "    FAIL" -ForegroundColor Red
}

function Test-OcioSysBundledPayload {
    Write-Host ""
    Write-Host "==> Package payload (ocio-sys bundled source)"
    Write-Host "    cargo package -p ocio-sys --allow-dirty --list"

    $stdoutPath = [System.IO.Path]::GetTempFileName()
    $stderrPath = [System.IO.Path]::GetTempFileName()
    try {
        $process = Start-Process `
            -FilePath "cargo" `
            -ArgumentList @("package", "-p", "ocio-sys", "--allow-dirty", "--list") `
            -NoNewWindow `
            -Wait `
            -PassThru `
            -RedirectStandardOutput $stdoutPath `
            -RedirectStandardError $stderrPath
        $exitCode = $process.ExitCode
        $stdout = if (Test-Path $stdoutPath) { Get-Content $stdoutPath -Raw } else { "" }
        $stderr = if (Test-Path $stderrPath) { Get-Content $stderrPath -Raw } else { "" }
        $text = @($stdout, $stderr) -join ""
    }
    finally {
        Remove-Item -LiteralPath $stdoutPath -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $stderrPath -ErrorAction SilentlyContinue
    }

    if ($text.Trim()) {
        Write-Host $text.TrimEnd()
    }

    if ($exitCode -ne 0) {
        $script:Failures += "Package payload (ocio-sys bundled source) failed."
        Write-Host "    FAIL" -ForegroundColor Red
        return
    }

    $hasBundledSource = $text -match 'OpenColorIO[/\\]CMakeLists\.txt' -or $text -match 'third_party[/\\]OpenColorIO'
    if (-not $hasBundledSource) {
        $script:Failures += "Packaged ocio-sys is missing its bundled OpenColorIO source tree."
        Write-Host "    FAIL: bundled source tree not present in packaged ocio-sys payload" -ForegroundColor Red
        return
    }

    Write-Host "    PASS" -ForegroundColor Green
}

function Get-OcioSysPackageDir {
    $packageRoots = @()

    if ($script:OcioSysPackageTargetDir) {
        $packageRoots += (Join-Path $script:OcioSysPackageTargetDir "package")
    }

    foreach ($packageRoot in $packageRoots) {
        if (-not (Test-Path -LiteralPath $packageRoot)) {
            continue
        }

        $match = Get-ChildItem -LiteralPath $packageRoot -Directory |
            Where-Object { $_.Name -eq "ocio-sys-$($sysPackage.version)" } |
            Select-Object -First 1 -ExpandProperty FullName

        if ($match) {
            return $match
        }
    }

    return $null
}

function New-PackageTargetDir {
    param(
        [Parameter(Mandatory = $true)]
        [string]$CrateName
    )

    $auditRoot = Join-Path $repoRoot "target/release-audit"
    Join-Path $auditRoot "$CrateName-$([guid]::NewGuid())"
}

function Ensure-StandalonePackageManifest {
    param(
        [Parameter(Mandatory = $true)]
        [string]$PackageDir
    )

    $manifestPath = Join-Path $PackageDir "Cargo.toml"
    if (-not (Test-Path -LiteralPath $manifestPath)) {
        return
    }

    $manifest = Get-Content -LiteralPath $manifestPath -Raw
    if ($manifest -match '(?m)^\[workspace\]\s*$') {
        return
    }

    Add-Content -LiteralPath $manifestPath -Value "`r`n[workspace]`r`n"
}

Invoke-Check -Name "Format" -Arguments @("fmt", "--all", "--", "--check")
Invoke-Check -Name "Clippy" -Arguments @("clippy", "--workspace", "--all-targets", "--no-default-features", "--features", "stub", "--", "-D", "warnings")
Invoke-Check -Name "Clippy (v2_6)" -Arguments @("clippy", "--workspace", "--all-targets", "--no-default-features", "--features", "stub,v2_6", "--", "-D", "warnings")
Invoke-Check -Name "Tests (stub)" -Arguments @("test", "--workspace", "--no-default-features", "--features", "stub")
Invoke-Check -Name "Tests (stub, v2_6)" -Arguments @("test", "--workspace", "--no-default-features", "--features", "stub,v2_6")
Invoke-Check -Name "Examples (stub)" -Arguments @("test", "--examples", "--no-default-features", "--features", "stub")
Invoke-Check -Name "Examples (stub, v2_6)" -Arguments @("test", "--examples", "--no-default-features", "--features", "stub,v2_6")
Invoke-Check `
    -Name "Docs (stub)" `
    -Arguments @("doc", "--workspace", "--no-deps", "--no-default-features", "--features", "stub") `
    -Environment @{ RUSTDOCFLAGS = "-D warnings" }
Invoke-Check `
    -Name "Docs (stub, v2_6)" `
    -Arguments @("doc", "--workspace", "--no-deps", "--no-default-features", "--features", "stub,v2_6") `
    -Environment @{ RUSTDOCFLAGS = "-D warnings" }
Invoke-Check -Name "Parity" -Arguments @("run", "--no-default-features", "--features", "stub", "--bin", "check_parity", "--quiet", "--", "--check-l3")

# Cargo stages interdependent workspace packages for verification before either
# has been published. Do not hide packaging failures as publish-order warnings.
$ocioSysPackageArgs = if ($IncludeTopLevelPackage) {
    @("package", "--workspace", "--allow-dirty")
} else {
    @("package", "-p", "ocio-sys", "--allow-dirty")
}
if ($Offline) {
    $ocioSysPackageArgs += "--offline"
}
$ocioSysPackageTargetDir = New-PackageTargetDir -CrateName "ocio-sys"
$script:OcioSysPackageTargetDir = $ocioSysPackageTargetDir
Invoke-Check `
    -Name "Package verification" `
    -Arguments $ocioSysPackageArgs `
    -Environment @{ CARGO_TARGET_DIR = $ocioSysPackageTargetDir }
Test-OcioSysBundledPayload

$ocioSysPackageDir = Get-OcioSysPackageDir
if ($ocioSysPackageDir) {
    Ensure-StandalonePackageManifest -PackageDir $ocioSysPackageDir
    $ocioSysBundledBuildArgs = @("build")
    if ($Offline) {
        $ocioSysBundledBuildArgs += "--offline"
    }
    Invoke-Check `
        -Name "Packaged default source fallback (ocio-sys)" `
        -Arguments $ocioSysBundledBuildArgs `
        -WorkingDirectory $ocioSysPackageDir `
        -Environment @{ PKG_CONFIG = "ocio-rs-release-audit-no-pkg-config" }
    $ocioSysV26BuildArgs = @("build", "--no-default-features", "--features", "bundled,v2_6", "--offline")
    Invoke-Check `
        -Name "Packaged bundled v2_6 build (ocio-sys, offline)" `
        -Arguments $ocioSysV26BuildArgs `
        -WorkingDirectory $ocioSysPackageDir
} else {
    $script:Failures += "Packaged bundled build (ocio-sys) could not locate extracted package directory."
    Write-Host ""
    Write-Host "==> Packaged bundled build (ocio-sys)"
    Write-Host "    FAIL" -ForegroundColor Red
}

if ($IncludeBundled) {
    Invoke-Check -Name "Tests (bundled)" -Arguments @("test", "--workspace", "--no-default-features", "--features", "bundled", "--", "--test-threads=1")
    Invoke-Check -Name "Tests (bundled, v2_6)" -Arguments @("test", "--workspace", "--no-default-features", "--features", "bundled,v2_6", "--", "--test-threads=1")
}

Write-Host ""
Write-Host "==> Release audit summary"

if ($script:Failures.Count -gt 0) {
    Write-Host "Failures:" -ForegroundColor Red
    foreach ($failure in $script:Failures) {
        Write-Host "  - $failure"
    }
    exit 1
}

Write-Host "Result: all selected release checks passed." -ForegroundColor Green
