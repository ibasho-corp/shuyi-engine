# Holds site/static/install.ps1 to HTTPS through redirects (ticket 3562),
# against scripts/install-redirect-servers.py: HTTPS, then plain HTTP, then
# HTTPS again. Under Windows PowerShell 5.1 and PowerShell 7 alike, the
# script must fail and nothing may reach the plain HTTP server, with
# SHA256SUMS sent on, and with SHA256SUMS fine and the archive sent on; a
# blind 5.1 download (Invoke-WebRequest) is the control, which goes through.
#
# Usage: pwsh -File scripts/install-redirect-test.ps1 <install.ps1> <version>
# Needs python and Git for Windows' openssl, and an administrator: the
# test's certificate is trusted for the run in the machine's root store,
# and taken out after. binaries.yml runs it on Windows.

param([string]$Script, [string]$Version)

$ErrorActionPreference = 'Stop'
$servers = Join-Path $PSScriptRoot 'install-redirect-servers.py'
$dir = Join-Path ([IO.Path]::GetTempPath()) ("shuyi-redirect-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $dir | Out-Null
Push-Location $dir
$openssl = Join-Path $env:ProgramFiles 'Git\usr\bin\openssl.exe'
& $openssl req -x509 -newkey rsa:2048 -nodes -keyout key.pem -out cert.pem -days 1 `
    -subj '/CN=localhost' -addext 'subjectAltName=DNS:localhost' 2> $null
if ($LASTEXITCODE -ne 0) { throw 'openssl could not make the certificate' }
$trusted = Import-Certificate -FilePath (Join-Path $dir 'cert.pem') -CertStoreLocation Cert:\LocalMachine\Root
$server = Start-Process python -ArgumentList $servers, 'cert.pem', 'key.pem' -PassThru -NoNewWindow
$failures = @()
try {
    $up = $false
    foreach ($try in 1..40) {
        if ((Test-NetConnection -ComputerName 127.0.0.1 -Port 18443 -WarningAction SilentlyContinue).TcpTestSucceeded) { $up = $true; break }
        Start-Sleep -Milliseconds 250
    }
    if (-not $up) { throw 'the test servers did not start' }

    # The control: Windows PowerShell 5.1's own redirects go through plain HTTP.
    powershell -NoProfile -Command "Invoke-WebRequest -UseBasicParsing https://localhost:18443/control -OutFile control.txt" 2> $null
    if (Test-Path contacted) {
        Write-Host 'control: a blind 5.1 download went through plain HTTP, as expected'
        Remove-Item contacted
    } else {
        Write-Host '::warning::control: a blind 5.1 download did not reach plain HTTP; the test still holds the script'
    }

    # Each source, and the file whose redirect must be refused.
    $cases = @(
        @{ From = 'https://localhost:18443'; File = 'SHA256SUMS' },
        @{ From = 'https://localhost:18443/sums-here'; File = 'shuyi-' }
    )
    foreach ($case in $cases) {
        $env:SHUYI_INSTALL_FROM = $case.From
        foreach ($shell in 'powershell', 'pwsh') {
            $said = & $shell -NoProfile -ExecutionPolicy Bypass -File $Script -Version $Version 2>&1 | Out-String
            $code = $LASTEXITCODE
            $what = "$shell from $($case.From)"
            Write-Host "--- $what (exit $code)"
            Write-Host $said
            if ($code -eq 0) { $failures += "$what installed through a redirect to plain HTTP" }
            # A child's error is wrapped at its window's width, 7's with a
            # `|` before each line: read with no space and no `|` at all.
            elseif (($said -replace '[\s|]', '') -notmatch "/$([regex]::Escape($case.File))\S*?wassentontohttp://.*?notoverHTTPS") {
                $failures += "$what failed, but not on $($case.File)'s redirect to plain HTTP"
            }
            if (Test-Path contacted) {
                $failures += "$what reached the plain HTTP address: $((Get-Content contacted) -join ', ')"
                Remove-Item contacted
            }
        }
    }
} finally {
    Remove-Item Env:SHUYI_INSTALL_FROM -ErrorAction SilentlyContinue
    Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
    Remove-Item -Path "Cert:\LocalMachine\Root\$($trusted.Thumbprint)" -ErrorAction SilentlyContinue
    Pop-Location
}
if ($failures) { throw ($failures -join "`n") }
Write-Host 'refused under 5.1 and 7, for SHA256SUMS and for the archive, and the plain HTTP address was never contacted'
# GitHub's pwsh step exits with the last program's code, here the last
# refused install's 1: the test passed, so say so.
exit 0
