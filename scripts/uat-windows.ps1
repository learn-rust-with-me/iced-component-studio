# Windows PowerShell 5.1+ / PowerShell 7. No admin actions or automatic manual PASS.
[CmdletBinding()]
param([switch]$PreflightOnly, [switch]$BuildOnly, [switch]$Gpu)
$ErrorActionPreference = 'Stop'
if ($PreflightOnly -and $BuildOnly) { throw 'Choose one non-desktop mode.' }
$Candidate = '8896b3d7c5177671c812ff50aa9a7569b9eb14b1'
$LockSha = 'ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f'
$Toolchain = '1.100.1'
$Mode = if ($PreflightOnly) { 'preflight-only' } elseif ($BuildOnly) { 'build-only' } else { 'desktop' }
$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Root = Join-Path ([IO.Path]::GetTempPath()) ('iced-studio-uat.' + [guid]::NewGuid().ToString('N'))
$Evidence = Join-Path $Root 'evidence'
$Work = Join-Path $Root 'candidate'
New-Item -ItemType Directory -Path $Evidence | Out-Null
Write-Host "UAT_ROOT=$Root"
Write-Host "Evidence: $Evidence"
@("candidate=$Candidate", "expected_lock_sha256=$LockSha", "mode=$Mode", "gpu_requested=$($Gpu.IsPresent)") | Set-Content (Join-Path $Evidence 'session.txt') -Encoding UTF8
Copy-Item (Join-Path $Repo 'docs/UAT-REPORT-TEMPLATE.md') (Join-Path $Evidence 'UAT-REPORT.md')
('step' + [char]9 + 'exit_code') | Set-Content (Join-Path $Evidence 'commands.tsv') -Encoding UTF8
function Run-Logged {
    param([string]$Step, [string]$Exe, [string[]]$ArgList)
    Write-Host "=== $Step ==="
    $oldPreference = $ErrorActionPreference
    $rc = 1
    try {
        # Native stderr is ordinary build output in Windows PowerShell.
        $ErrorActionPreference = 'Continue'
        & $Exe @ArgList 2>&1 | ForEach-Object { $_.ToString() } | Tee-Object -FilePath (Join-Path $Evidence "$Step.log") | Out-Host
        $rc = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $oldPreference
    }
    ($Step + [char]9 + $rc) | Add-Content (Join-Path $Evidence 'commands.tsv') -Encoding UTF8
    if ($rc -ne 0) { throw "$Step failed ($rc)" }
}
function Verify-Source {
    param([string]$Phase)
    $actual = (git rev-parse HEAD)
    if ($LASTEXITCODE -ne 0 -or $actual -ne $Candidate) { throw 'Candidate SHA mismatch' }
    $actual | Set-Content (Join-Path $Evidence "head-$Phase.txt") -Encoding UTF8
    $hash = (Get-FileHash Cargo.lock -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  Cargo.lock" | Set-Content (Join-Path $Evidence "lock-$Phase.sha256") -Encoding UTF8
    if ($hash -ne $LockSha) { throw 'Cargo.lock SHA-256 mismatch' }
    $dirty = @(git status --porcelain --untracked-files=no)
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read tracked Git status' }
    [IO.File]::WriteAllText((Join-Path $Evidence "git-status-$Phase.txt"), ($dirty -join [Environment]::NewLine))
    if ($dirty.Count -ne 0) { throw 'Candidate has tracked modifications' }
}
function Record-Binary {
    param([string]$Path, [string]$Name)
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $([IO.Path]::GetFileName($Path))" | Set-Content (Join-Path $Evidence "$Name.sha256") -Encoding UTF8
}
$oldBackend = $env:ICED_BACKEND
$oldTarget = $env:CARGO_TARGET_DIR
$exitCode = 1
$pushed = $false
try {
    Get-Command git -ErrorAction Stop | Out-Null
    Run-Logged 'candidate-present' 'git' @('-C', $Repo, 'cat-file', '-e', "$Candidate^{commit}")
    Run-Logged 'clone' 'git' @('clone', '--no-local', '--no-checkout', '--no-tags', '-c', 'core.autocrlf=false', $Repo, $Work)
    Push-Location $Work
    $pushed = $true
    Run-Logged 'checkout' 'git' @('checkout', '--detach', $Candidate)
    Verify-Source 'before'
    @(
        (Get-Date).ToUniversalTime().ToString('o')
        [Environment]::OSVersion.VersionString
        "user_interactive=$([Environment]::UserInteractive)"
        "session_id=$([Diagnostics.Process]::GetCurrentProcess().SessionId)"
    ) | Set-Content (Join-Path $Evidence 'system.txt') -Encoding UTF8
    try {
        Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion | Format-List | Out-String | Add-Content (Join-Path $Evidence 'system.txt') -Encoding UTF8
    } catch {
        'GPU metadata unavailable; operator must record it.' | Add-Content (Join-Path $Evidence 'system.txt') -Encoding UTF8
    }
    if (-not $PreflightOnly) {
        if ($Mode -eq 'desktop' -and (-not [Environment]::UserInteractive -or [Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0)) { throw 'Run from an interactive desktop, or use -BuildOnly.' }
        Get-Command rustup -ErrorAction Stop | Out-Null
        $env:CARGO_TARGET_DIR = Join-Path $Work 'target'
        Run-Logged 'toolchain' 'rustup' @('toolchain', 'install', $Toolchain, '--profile', 'minimal')
        Run-Logged 'rustc' 'rustc' @("+$Toolchain", '-Vv')
        Run-Logged 'cargo' 'cargo' @("+$Toolchain", '-V')
        Run-Logged 'build-cpu' 'cargo' @("+$Toolchain", 'build', '--locked', '-p', 'component-gallery')
        $Gallery = Join-Path $env:CARGO_TARGET_DIR 'debug/component-gallery.exe'
        Record-Binary $Gallery 'gallery-cpu'
        Run-Logged 'build-consumer' 'cargo' @("+$Toolchain", 'build', '--locked', '-p', 'studio-ui', '--example', 'consumer')
        $Consumer = Join-Path $env:CARGO_TARGET_DIR 'debug/examples/consumer.exe'
        Record-Binary $Consumer 'consumer-cpu'
        if ($Mode -eq 'desktop') {
            $env:ICED_BACKEND = 'tiny-skia'
            Write-Host 'Perform U01-U09 CPU checks in Gallery; close it when done.'
            Run-Logged 'gallery-cpu' $Gallery @()
            Write-Host 'Perform U10 in the consumer; close it when done.'
            Run-Logged 'consumer-cpu' $Consumer @()
        }
        if ($Gpu) {
            Run-Logged 'build-gpu' 'cargo' @("+$Toolchain", 'build', '--locked', '-p', 'component-gallery', '--features', 'gpu')
            Record-Binary $Gallery 'gallery-wgpu'
            if ($Mode -eq 'desktop') {
                $env:ICED_BACKEND = 'wgpu'
                Write-Host 'Forced WGPU; record actual adapter/driver evidence, not just exit code.'
                Run-Logged 'gallery-wgpu' $Gallery @()
            }
        }
    }
    Verify-Source 'after'
    if ($Mode -ne 'desktop') {
        'No desktop executable launched.' | Add-Content (Join-Path $Evidence 'session.txt') -Encoding UTF8
    } else {
        'Launch commands completed; manual cases still require operator evidence.' | Add-Content (Join-Path $Evidence 'session.txt') -Encoding UTF8
    }
    $exitCode = 0
} catch {
    $_.ToString() | Add-Content (Join-Path $Evidence 'failure.txt') -Encoding UTF8
    Write-Host $_.ToString()
} finally {
    if ($pushed) { Pop-Location }
    $env:ICED_BACKEND = $oldBackend
    $env:CARGO_TARGET_DIR = $oldTarget
    "harness_exit=$exitCode" | Add-Content (Join-Path $Evidence 'session.txt') -Encoding UTF8
    Write-Host "Evidence (review/redact before sharing): $Evidence"
    Write-Host 'Manual UAT status is NOT RUN until filled from actual observations.'
}
exit $exitCode
