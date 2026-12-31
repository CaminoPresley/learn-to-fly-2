# Installs or updates Learn to Fly 2 on Windows for the current user, then starts it:
#
#   irm https://raw.githubusercontent.com/CaminoPresley/learn-to-fly-2/main/rust-port/install.ps1 | iex
#
# Uninstall it from Settings > Apps. Saves are kept.
# Set these first to change what it does, for example `$env:LTF_VERSION = '0.1.0'`:
#   LTF_NO_START  1 to install without starting the game
#   LTF_VERSION   install that release instead of the latest
#   LTF_BASE_URL  download the files from this URL instead of GitHub

# A child scope: `iex` runs in the caller's session, so nothing here may leak or call exit.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # Windows PowerShell downloads far slower with it on.

    $bin = 'learn-to-fly-2'
    $title = 'Learn to Fly 2'
    $releases = 'https://github.com/CaminoPresley/learn-to-fly-2/releases'

    if (-not [Environment]::Is64BitOperatingSystem) { throw "$title needs 64-bit Windows." }
    # Windows PowerShell on older systems does not offer TLS 1.2 by itself.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $url = if ($env:LTF_BASE_URL) { $env:LTF_BASE_URL.TrimEnd('/') }
    elseif ($env:LTF_VERSION) { "$releases/download/v$($env:LTF_VERSION.TrimStart('v'))" }
    else { "$releases/latest/download" }

    $asset = "$bin-windows-x64.exe"
    $dir = "$env:LOCALAPPDATA\Programs\$title"
    $exe = "$dir\$bin.exe"
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) "$title.lnk"
    $entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$bin"

    $tmp = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        Write-Host "Downloading $title..."
        Invoke-WebRequest -UseBasicParsing "$url/SHA256SUMS" -OutFile "$tmp\SHA256SUMS"
        Invoke-WebRequest -UseBasicParsing "$url/$asset" -OutFile "$tmp\$asset"
        $want = Get-Content "$tmp\SHA256SUMS" | ForEach-Object { $hash, $name = $_ -split '\s+\*?', 2; if ($name -eq $asset) { $hash } }
        if (-not $want) { throw "SHA256SUMS does not list $asset." }
        if ((Get-FileHash -Algorithm SHA256 "$tmp\$asset").Hash -ne $want) { throw "$asset does not match its checksum, so nothing was installed." }

        New-Item -ItemType Directory -Force $dir | Out-Null
        # Copies beside the old version, then swaps, so that one stays until this one is complete.
        try {
            Copy-Item -Force "$tmp\$asset" "$exe.new"
            if (Test-Path $exe) { [IO.File]::Replace("$exe.new", $exe, [NullString]::Value) }
            else { Move-Item "$exe.new" $exe }
        }
        catch {
            Remove-Item -Force -ErrorAction SilentlyContinue "$exe.new"
            if (Get-Process $bin -ErrorAction SilentlyContinue | Where-Object Path -eq $exe) {
                throw "$title is running, so it was not updated. Close it and try again."
            }
            throw "Could not write ${exe}: $($_.Exception.Message)"
        }
    }
    finally {
        Remove-Item -Recurse -Force $tmp
    }

    # An entry in Settings > Apps, with the script it runs to uninstall.
    Set-Content -Encoding UTF8 "$dir\uninstall.ps1" @"
`$ErrorActionPreference = 'Stop'
if (Get-Process '$bin' -ErrorAction SilentlyContinue | Where-Object Path -eq "`$PSScriptRoot\$bin.exe") {
    (New-Object -ComObject WScript.Shell).Popup('Close $title, then uninstall it again.', 0, '$title', 48) | Out-Null
    exit 1
}
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path ([Environment]::GetFolderPath('Programs')) '$title.lnk')
Remove-Item -Recurse -Force '$entry'
Remove-Item -Recurse -Force `$PSScriptRoot
"@
    $uninstall = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$dir\uninstall.ps1`""
    New-Item -Force $entry | Out-Null
    $values = @{
        DisplayName          = $title
        DisplayIcon          = $exe
        DisplayVersion       = (Get-Item $exe).VersionInfo.ProductVersion
        Publisher            = 'CaminoPresley'
        InstallLocation      = $dir
        UninstallString      = $uninstall
        QuietUninstallString = $uninstall
    }
    $values.GetEnumerator() | ForEach-Object { New-ItemProperty $entry -Name $_.Key -Value $_.Value | Out-Null }
    'NoModify', 'NoRepair' | ForEach-Object { New-ItemProperty $entry -Name $_ -Value 1 -PropertyType DWord | Out-Null }
    New-ItemProperty $entry -Name EstimatedSize -Value ([int]((Get-Item $exe).Length / 1KB)) -PropertyType DWord | Out-Null

    try {
        $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
        $link.TargetPath = $exe
        $link.WorkingDirectory = $dir
        $link.Save()
        Write-Host "Installed $title. Find it in the Start menu."
    }
    catch { Write-Warning "Installed $exe, but could not add it to the Start menu: $($_.Exception.Message)" }
    if (-not $env:LTF_NO_START) { Start-Process $exe -WorkingDirectory $dir }
}
