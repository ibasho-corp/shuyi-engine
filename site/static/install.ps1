# Installs Shuyi Engine's tools, the program `shuyi`, from the prebuilt
# archive of a GitHub Release (ticket 3562), on Windows:
#
#   irm <the site>/install.ps1 | iex
#   & ([scriptblock]::Create((irm <the site>/install.ps1))) -Version 0.1.0
#
# where <the site> is the engine's website, which serves this file: the
# book's quick start gives the line in full.
#
# It downloads the latest release's archive (or that of -Version), checks
# it against the release's SHA256SUMS and refuses it on a mismatch, then
# puts shuyi.exe in %USERPROFILE%\.cargo\bin if that folder exists, else in
# %LOCALAPPDATA%\shuyi\bin. No administrator. Then it says what to run
# next: `shuyi setup`, which installs what a game builds with, and the
# sidecar install the engine recommends.
#
# SHUYI_INSTALL_FROM, a folder or a URL holding the archive and SHA256SUMS,
# replaces the release's address: the engine's CI tests this script with it.
# A failure throws, never `exit`: under `iex`, exit would close the
# terminal.

param([string]$Version = '')

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# Downloads $Url to the file $Out over HTTPS only, every redirect included:
# redirects are followed here, one at a time, and a hop to anything but
# HTTPS is refused before it is requested. Windows PowerShell 5.1's own
# redirects would follow HTTPS to plain HTTP and back, which a check of
# the last address can't see. scripts/install-redirect-test.ps1 holds it.
function Save-OverHttps([string]$Url, [string]$Out) {
    Add-Type -AssemblyName System.Net.Http
    # Windows PowerShell 5.1's .NET may offer only older TLS by default.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $handler = New-Object System.Net.Http.HttpClientHandler
    $handler.AllowAutoRedirect = $false
    $client = New-Object System.Net.Http.HttpClient($handler)
    try {
        $uri = [Uri]$Url
        for ($hop = 0; $hop -le 10; $hop++) {
            if ($uri.Scheme -ne 'https') {
                throw "shuyi-install: $Url was sent on to $uri, not over HTTPS: refusing it"
            }
            $response = $client.GetAsync($uri).GetAwaiter().GetResult()
            try {
                $code = [int]$response.StatusCode
                if ($code -ge 300 -and $code -lt 400 -and $response.Headers.Location) {
                    $uri = New-Object Uri($uri, $response.Headers.Location)
                    continue
                }
                if (-not $response.IsSuccessStatusCode) { throw "HTTP $code from $uri" }
                $file = [IO.File]::Create($Out)
                try { $null = $response.Content.CopyToAsync($file).GetAwaiter().GetResult() } finally { $file.Dispose() }
                return
            } finally {
                $response.Dispose()
            }
        }
        throw "shuyi-install: $Url redirects more than 10 times"
    } finally {
        $client.Dispose()
    }
}

function Install-Shuyi([string]$Version) {
    $repo = 'ibasho-corp/shuyi-engine'
    $fromSource = 'cargo install --locked shuyi-cli'
    $fromRepository = "cargo install --locked --git https://github.com/$repo shuyi-cli"
    $Version = $Version.TrimStart('v')

    # Windows on Arm runs the x86_64 program, emulated.
    $cpu = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture
    if ($cpu -ne 'X64' -and $cpu -ne 'Arm64') {
        throw "shuyi-install: no prebuilt shuyi for the CPU ${cpu}: build from source: $fromSource"
    }
    $target = 'x86_64-pc-windows-msvc'

    $from = $env:SHUYI_INSTALL_FROM
    if (-not $Version) {
        if ($from) { throw 'shuyi-install: SHUYI_INSTALL_FROM needs -Version' }
        try {
            $latest = Invoke-RestMethod -UseBasicParsing "https://api.github.com/repos/$repo/releases/latest"
            $Version = "$($latest.tag_name)".TrimStart('v')
        } catch {
            Write-Host "shuyi-install: GitHub didn't name Shuyi Engine's latest release, so nothing was installed."
            Write-Host 'shuyi-install: Try again, or build shuyi from its repository (it takes some minutes, and needs Rust and a C linker):'
            Write-Host "shuyi-install:   $fromRepository"
            throw 'shuyi-install: no latest release found'
        }
    }
    if (-not $from) { $from = "https://github.com/$repo/releases/download/v$Version" }

    $name = "shuyi-$Version-$target"
    $archive = "$name.zip"
    $work = Join-Path ([System.IO.Path]::GetTempPath()) ("shuyi-install-" + [guid]::NewGuid())
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        # A folder is read where it is; an address is downloaded, over
        # HTTPS only.
        if ($from -match '^http://') { throw "shuyi-install: $from is plain HTTP: give an https:// address or a folder" }
        function Get-ReleaseFile([string]$file) {
            if ($from -match '^https://') {
                Save-OverHttps "$from/$file" (Join-Path $work $file)
            } else {
                Copy-Item (Join-Path $from $file) (Join-Path $work $file)
            }
        }
        Write-Host "shuyi-install: downloading $archive (shuyi $Version for $target)"
        # A refusal of this script's own (`shuyi-install: …`) is said as it is.
        try { Get-ReleaseFile 'SHA256SUMS' } catch {
            if ("$_" -like 'shuyi-install:*') { throw }
            throw "shuyi-install: no SHA256SUMS for ${Version}: is $Version a release of Shuyi Engine?"
        }
        try { Get-ReleaseFile $archive } catch {
            if ("$_" -like 'shuyi-install:*') { throw }
            throw "shuyi-install: no $archive in the release $Version"
        }
        $expected = Get-Content (Join-Path $work 'SHA256SUMS') |
            ForEach-Object { $hash, $file = $_ -split '\s+', 2; if ($file -and $file.TrimStart('*') -eq $archive) { $hash } } |
            Select-Object -First 1
        if (-not $expected) { throw "shuyi-install: SHA256SUMS lists no $archive" }
        $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $work $archive)).Hash.ToLowerInvariant()
        if ($actual -ne $expected.ToLowerInvariant()) {
            throw "shuyi-install: the SHA-256 of $archive is $actual, but SHA256SUMS says ${expected}: refusing it, nothing was installed"
        }

        Expand-Archive -Path (Join-Path $work $archive) -DestinationPath $work
        $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
        $dir = if (Test-Path $cargoBin) { $cargoBin } else { Join-Path $env:LOCALAPPDATA 'shuyi\bin' }
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        $exe = Join-Path $dir 'shuyi.exe'
        $new = Join-Path $dir 'shuyi.new.exe'
        $old = Join-Path $dir 'shuyi.old.exe'
        # Copied beside it first, so a failed copy leaves the old one in place.
        Copy-Item -Force (Join-Path $work "$name\shuyi.exe") $new
        # A running shuyi.exe can't be overwritten, but it can be renamed.
        if (Test-Path $exe) { Move-Item -Force $exe $old }
        try {
            Move-Item -Force $new $exe
        } catch {
            if (Test-Path $old) { Move-Item -Force $old $exe }
            throw "shuyi-install: could not put shuyi.exe in ${dir}: $_"
        }
        Remove-Item -Force $old -ErrorAction SilentlyContinue
        Write-Host "shuyi-install: installed shuyi $Version in $dir"

        $onPath = ($env:Path -split ';') | Where-Object { $_.TrimEnd('\') -ieq $dir.TrimEnd('\') }
        if (-not $onPath) {
            # In a single-quoted literal, an apostrophe is written twice.
            $quoted = $dir.Replace("'", "''")
            Write-Host "shuyi-install: $dir is not on your PATH. Add it, for this terminal and the next ones:"
            Write-Host ("shuyi-install:   `$env:Path = '$quoted;' + `$env:Path; [Environment]::SetEnvironmentVariable('Path', " +
                "'$quoted;' + [Environment]::GetEnvironmentVariable('Path', 'User'), 'User')")
        }
        Write-Host 'shuyi-install: next, install what a game builds with (Rust and a C linker):'
        Write-Host 'shuyi-install:   shuyi setup --yes'
        Write-Host 'shuyi-install: then make a game:'
        Write-Host 'shuyi-install:   shuyi new my-game --template blank'
        # What the engine recommends beside it, never needs: a copy of
        # RECOMMENDATION in crates/cli/src/contract/doctor/sidecar.rs, whose
        # test holds it equal.
        Write-Host 'shuyi-install: For best results, use Shuyi Crew and Shuyi Studio beside the engine.'
        Write-Host 'shuyi-install: Shuyi Crew runs many coding agents on one game at once, and Shuyi Studio'
        Write-Host 'shuyi-install: makes Claude Code one pane for that work. Each is its own install, and'
        Write-Host 'shuyi-install: no game needs them:'
        Write-Host 'shuyi-install:   cargo install shuyi-crew --locked'
        Write-Host 'shuyi-install:   claude plugin install shuyi-studio --marketplace ibasho-corp/shuyi-crew'
    } finally {
        Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
    }
}

Install-Shuyi $Version
