# Spicetify installer for Windows
# Usage: iwr -useb https://raw.githubusercontent.com/spicetify/cli/main/scripts/install.ps1 | iex

$ErrorActionPreference = "Stop"

$repo = "spicetify/cli"
$installDir = Join-Path $env:APPDATA "spicetify"
$assetPattern = "spicetify-windows-x64.zip"

Write-Host "=== Spicetify Installer (Windows) ===" -ForegroundColor Green

# 1. Check for administrator privileges.
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Warning "Administrator privileges not detected. Installing to user directory anyway."
}

# 2. Fetch the latest release metadata from GitHub Releases.
Write-Host "Fetching the latest release info..."
$release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers @{ "User-Agent" = "spicetify-installer" }
$version = $release.tag_name
Write-Host "Latest version: $version"

$asset = $release.assets | Where-Object { $_.name -eq $assetPattern }
if (-not $asset) {
    throw "Asset '$assetPattern' not found in release $version."
}

$downloadUrl = $asset.browser_download_url
$zipPath = Join-Path $env:TEMP "spicetify-$version.zip"
$extractDir = Join-Path $env:TEMP "spicetify-$version"

# 3. Download and extract.
Write-Host "Downloading $assetPattern ..."
Invoke-WebRequest -Uri $downloadUrl -OutFile $zipPath

Write-Host "Extracting..."
if (Test-Path $extractDir) {
    Remove-Item -Recurse -Force $extractDir
}
Expand-Archive -Path $zipPath -DestinationPath $extractDir -Force

# 4. Install into %AppData%\spicetify\.
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Get-ChildItem -Path $extractDir -Recurse -Filter "spicetify.exe" | ForEach-Object {
    Copy-Item -Path $_.FullName -Destination (Join-Path $installDir "spicetify.exe") -Force
}
Remove-Item -Recurse -Force $zipPath
Remove-Item -Recurse -Force $extractDir

# 5. Add to PATH.
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$installDir*") {
    $newPath = if ($userPath) { "$userPath;$installDir" } else { $installDir }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "Added '$installDir' to your PATH (user)."
}

# 6. Confirm.
Write-Host ""
Write-Host "Spicetify installed successfully!" -ForegroundColor Green
Write-Host "Restart your terminal, then run: spicetify --version"