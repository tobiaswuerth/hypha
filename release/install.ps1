# Installs Hypha for the current user: it downloads the build for Windows from Hypha's releases, checks it against the
# SHA256SUMS of that release, puts the one binary into %LOCALAPPDATA%\Programs\hypha and adds that folder to your
# PATH. Run it again to update, also while Hypha runs: the running one keeps its file, as hypha.exe.old.
#
#   HYPHA_VERSION   the version to install, such as 0.1.0, in place of the latest
#   HYPHA_INSTALL   the folder that gets the binary, in place of %LOCALAPPDATA%\Programs\hypha
#   HYPHA_RELEASES  where the releases are, in place of Hypha's on GitHub
#
# Everything runs in one block, so that a download cut short runs nothing and no setting of it stays in your shell.

& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol =
        [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    if (-not [Environment]::Is64BitOperatingSystem) {
        throw 'install.ps1: there is no build for 32-bit Windows: build Hypha from its source, as its README.md says'
    }
    $releases = 'https://github.com/tobiaswuerth/hypha/releases'
    if ($env:HYPHA_RELEASES) { $releases = $env:HYPHA_RELEASES }
    $from = "$releases/latest/download"
    if ($env:HYPHA_VERSION) { $from = "$releases/download/v$($env:HYPHA_VERSION)" }
    $folder = Join-Path $env:LOCALAPPDATA 'Programs\hypha'
    if ($env:HYPHA_INSTALL) { $folder = $env:HYPHA_INSTALL }
    $name = 'hypha-x86_64-pc-windows-msvc'
    $binary = Join-Path $folder 'hypha.exe'
    $before = "$binary.old"

    $work = Join-Path ([IO.Path]::GetTempPath()) "hypha-$([Guid]::NewGuid().ToString('N'))"
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        $archive = Join-Path $work "$name.zip"
        $sums = Join-Path $work 'SHA256SUMS'
        foreach ($file in "$name.zip", 'SHA256SUMS') {
            try {
                Invoke-WebRequest -UseBasicParsing -TimeoutSec 600 -Uri "$from/$file" -OutFile (Join-Path $work $file)
            } catch {
                throw "install.ps1: could not download $from/$file ($($_.Exception.Message)): check the network, " +
                    'and the version if you named one, then run this again'
            }
        }
        $named = Get-Content $sums | Where-Object { $_ -match "^[0-9a-f]{64}  $([regex]::Escape("$name.zip"))$" }
        if (-not $named) {
            throw "install.ps1: the SHA256SUMS of the release do not name $name.zip, so the download cannot be " +
                'checked: run this again'
        }
        $expected = ([string]$named).Substring(0, 64)
        if ((Get-FileHash -Algorithm SHA256 -Path $archive).Hash -ne $expected) {
            throw "install.ps1: $name.zip is not the file its release names in SHA256SUMS: run this again, and do " +
                'not use the file if it stays'
        }
        Expand-Archive -Path $archive -DestinationPath $work
        New-Item -ItemType Directory -Force -Path $folder | Out-Null
        if (Test-Path $before) {
            try {
                Remove-Item -Force $before
            } catch {
                throw "install.ps1: $before is still running, left by an earlier update: stop that Hypha and the " +
                    'agents that use it, then run this again'
            }
        }
        if (Test-Path $binary) { Move-Item -Path $binary -Destination $before }
        Move-Item -Path (Join-Path $work "$name\hypha.exe") -Destination $binary
    } finally {
        Remove-Item -Recurse -Force $work
    }

    $answered = & $binary --version
    if ($LASTEXITCODE -ne 0) {
        throw "install.ps1: $binary does not run. If Windows misses VCRUNTIME140.dll, install the Visual C++ " +
            'Redistributable from https://aka.ms/vs/17/release/vc_redist.x64.exe, then run this again'
    }
    Write-Output "installed $answered as $binary"

    # The user's PATH as the registry holds it, with names such as %USERPROFILE% left as they are.
    $environment = Get-Item 'HKCU:\Environment'
    $path = [string]$environment.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    $listed = @($path -split ';' | Where-Object { $_ })
    if ($listed -notcontains $folder) {
        $longer = ($listed + $folder) -join ';'
        Set-ItemProperty -Path 'HKCU:\Environment' -Name 'Path' -Value $longer -Type ExpandString
        # Writing a variable through .NET tells the running programs that the environment changed.
        [Environment]::SetEnvironmentVariable('HYPHA_INSTALLED', '1', 'User')
        [Environment]::SetEnvironmentVariable('HYPHA_INSTALLED', $null, 'User')
        Write-Output "added $folder to your PATH: open a new terminal to use it"
    }
}
