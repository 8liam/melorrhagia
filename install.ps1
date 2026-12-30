# Install Melorrhagia on Windows (x64).
#
#   irm https://raw.githubusercontent.com/8liam/melorrhagia/main/install.ps1 | iex
#
# Environment:
#   MELORRHAGIA_VERSION      Release to install, e.g. 0.1.0-alpha.8. Defaults to the newest.
#   MELORRHAGIA_INSTALL_DIR  Install folder. Defaults to %LOCALAPPDATA%\Programs\melorrhagia.

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$Repo = '8liam/melorrhagia'
$Platform = 'windows-x64'

function Fail([string]$Message) {
    Write-Host "Melorrhagia install: $Message" -ForegroundColor Red
    throw $Message
}

$arch = $env:PROCESSOR_ARCHITEW6432
if (-not $arch) { $arch = $env:PROCESSOR_ARCHITECTURE }
if ($arch -ne 'AMD64') {
    Fail "no build for Windows $arch. Builds exist for Windows x64, macOS Apple Silicon and Linux x86_64."
}

[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

if ($env:MELORRHAGIA_VERSION) {
    $version = $env:MELORRHAGIA_VERSION.TrimStart('v')
    $url = "https://github.com/$Repo/releases/download/v$version/melorrhagia-$version-$Platform.zip"
} else {
    # Releases are listed newest first. Take the newest one that has a Windows build,
    # prereleases included.
    $releases = Invoke-RestMethod -UseBasicParsing -Headers @{ Accept = 'application/vnd.github+json' } `
        -Uri "https://api.github.com/repos/$Repo/releases?per_page=30"
    $asset = $releases |
        ForEach-Object { $_.assets } |
        Where-Object { $_.name -like "melorrhagia-*-$Platform.zip" } |
        Select-Object -First 1
    if (-not $asset) { Fail "could not find a $Platform release at https://github.com/$Repo/releases" }
    $url = $asset.browser_download_url
}

$archive = Split-Path -Leaf $url
$version = $archive -replace '^melorrhagia-', '' -replace "-$Platform\.zip$", ''
$dest = if ($env:MELORRHAGIA_INSTALL_DIR) { $env:MELORRHAGIA_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\melorrhagia' }
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("melorrhagia-install-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null

try {
    Write-Host "Downloading Melorrhagia $version for $Platform"
    $zip = Join-Path $tmp $archive
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $zip
    Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$zip.sha256"

    $expected = ((Get-Content -Raw "$zip.sha256").Trim() -split '\s+')[0].ToLowerInvariant()
    $actual = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLowerInvariant()
    if ($expected -ne $actual) { Fail "checksum mismatch for $archive" }
    Write-Host 'Checksum verified'

    $unpacked = Join-Path $tmp 'unpacked'
    Expand-Archive -Path $zip -DestinationPath $unpacked
    if (-not (Test-Path (Join-Path $unpacked 'melorrhagia.exe'))) { Fail 'archive has no melorrhagia.exe' }

    if (Get-Process -Name melorrhagia -ErrorAction SilentlyContinue) {
        Fail 'Melorrhagia is running. Close it and run the installer again.'
    }
    if (Test-Path $dest) {
        # Only replace a folder that holds an earlier Melorrhagia install.
        $previous = Join-Path $dest 'melorrhagia.exe'
        $empty = -not (Get-ChildItem -Force $dest | Select-Object -First 1)
        if (-not ((Test-Path $previous) -or $empty)) {
            Fail "$dest exists and is not a Melorrhagia install. Set MELORRHAGIA_INSTALL_DIR to another folder."
        }
        Remove-Item -Recurse -Force $dest
    }
    New-Item -ItemType Directory -Path (Split-Path -Parent $dest) -Force | Out-Null
    Move-Item -Path $unpacked -Destination $dest

    $exe = Join-Path $dest 'melorrhagia.exe'
    $programs = [Environment]::GetFolderPath('Programs')
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut((Join-Path $programs 'Melorrhagia.lnk'))
    $shortcut.TargetPath = $exe
    $shortcut.WorkingDirectory = $dest
    $shortcut.Save()

    # The build from the Blood sources opens a project named on its command line.
    if (Test-Path (Join-Path $dest 'melorrhagia.dll')) {
        $classes = 'HKCU:\Software\Classes'
        $type = 'Melorrhagia.Project'
        New-Item -Force -Path "$classes\$type\DefaultIcon", "$classes\$type\shell\open\command", `
            "$classes\.osp\OpenWithProgids" | Out-Null
        Set-Item -Path "$classes\$type" -Value 'Melorrhagia project'
        Set-Item -Path "$classes\$type\DefaultIcon" -Value "`"$exe`",0"
        Set-Item -Path "$classes\$type\shell\open\command" -Value "`"$exe`" `"%1`""
        Set-Item -Path "$classes\.osp" -Value $type
        Set-ItemProperty -Path "$classes\.osp\OpenWithProgids" -Name $type -Value ''
    }

    Write-Host "Installed $exe"
    Write-Host 'Start it from the Start menu: Melorrhagia'
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
