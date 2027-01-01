# Installs the package in dist\ with install.ps1 from a local server, waits for the game it starts
# to save a screenshot, lets it update itself, updates with the installer, then uninstalls. It installs into your real user profile.
#Requires -PSEdition Desktop
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$app = @{}
Get-Content packaging\app.env | Where-Object { $_ -match '^(\w+)="(.*)"$' } | ForEach-Object { $app[$Matches[1]] = $Matches[2] }
$bin = $app.BIN
$dir = "$env:LOCALAPPDATA\Programs\$($app.TITLE)"
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) "$($app.TITLE).lnk"
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$bin"
function Assert($ok, $message) { if (-not $ok) { throw $message } }
# Wait-Process is content with an exit code, which a process has before it is gone.
function Wait-Gone($message) {
    for ($i = 0; Get-Process $bin -ErrorAction SilentlyContinue; $i++) {
        Assert ($i -lt 300) $message
        Start-Sleep -Milliseconds 100
    }
}
function Stop-Game($process) {
    $process | Stop-Process
    Wait-Gone 'the stopped game did not go away'
}
Assert (-not (Test-Path $dir)) "$dir already exists: uninstall it first"

$work = New-Item -ItemType Directory (Join-Path $env:TEMP "ltf-$(Get-Random)")
New-Item -ItemType Directory -Force target\smoke | Out-Null
$shot = Join-Path $PWD 'target\smoke\screenshot.png'
if (Test-Path $shot) { Remove-Item $shot }
$name = "$bin-windows-x64.exe"
Copy-Item "dist\$name" $work
Copy-Item install.ps1 $work
$hash = (Get-FileHash "dist\$name").Hash.ToLower()
$port = 8765
$server = Start-Job -ArgumentList $port, $work.FullName {
    param($port, $root)
    $listener = New-Object Net.HttpListener
    $listener.Prefixes.Add("http://localhost:$port/")
    $listener.Start()
    do {
        $context = $listener.GetContext()
        $file = Join-Path $root $context.Request.Url.LocalPath.TrimStart('/')
        if (Test-Path -PathType Leaf $file) {
            $bytes = [IO.File]::ReadAllBytes($file)
            $context.Response.ContentType = 'text/plain'
            $context.Response.ContentLength64 = $bytes.Length
            $context.Response.OutputStream.Write($bytes, 0, $bytes.Length)
        }
        else { $context.Response.StatusCode = 404 }
        $context.Response.Close()
    } until ($context.Request.Url.LocalPath -eq '/stop')
}
$url = "http://localhost:$port"
$saved = $env:LTF_BASE_URL, $env:LTF_SHOT, $env:LTF_SHOT_WINDOW, $env:LTF_SHOT_FRAMES, $env:LTF_NO_START, $env:LTF_DATA, $env:LTF_UPDATE_URL
try {
    $env:LTF_BASE_URL = $url
    for ($i = 0; ; $i++) {
        try { Invoke-WebRequest -UseBasicParsing "$url/install.ps1" | Out-Null; break }
        catch { if ($i -gt 50) { throw }; Start-Sleep -Milliseconds 200 }
    }

    '== A bad checksum must stop the install'
    Set-Content -Encoding ascii "$work\SHA256SUMS" "$('0' * 64)  $name"
    $env:LTF_NO_START = '1'
    $refused = $false
    try { Invoke-RestMethod "$url/install.ps1" | Invoke-Expression } catch { $refused = $true; "$_" }
    Assert $refused 'install.ps1 accepted a bad checksum'
    Assert (-not (Test-Path "$dir\$bin.exe")) 'the bad download was installed'
    Set-Content -Encoding ascii "$work\SHA256SUMS" "$hash  $name"

    '== Install and start'
    $env:LTF_NO_START = $null
    $env:LTF_SHOT = $shot
    $env:LTF_SHOT_WINDOW = '1'
    $started = [Diagnostics.Stopwatch]::StartNew()
    Invoke-RestMethod "$url/install.ps1" | Invoke-Expression
    for ($i = 0; $i -lt 240 -and -not (Test-Path $shot); $i++) { Start-Sleep -Milliseconds 500 }
    Assert (Test-Path $shot) 'the game did not save a screenshot'
    Wait-Gone 'the game did not quit'
    # An empty picture of this size is only a few kilobytes.
    Assert ((Get-Item $shot).Length -gt 40000) 'the screenshot is empty'
    "Screenshot after $([int]$started.Elapsed.TotalSeconds)s, $((Get-Item $shot).Length) bytes"
    Assert (Test-Path $shortcut) 'no Start menu shortcut'

    '== The game updates itself'
    $release = New-Item -ItemType Directory "$work\download\v99.0.0"
    New-Item -ItemType Directory "$work\latest\download" | Out-Null
    Set-Content -Encoding ascii "$work\latest\download\VERSION" '99.0.0'
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
    $answer = "$(& "$dir\$bin.exe" --version | Out-String)".Trim()
    Assert ($answer -eq $version) "the game calls itself '$answer', not $version"
    # The game starts a new version with --version before it takes it.
    Add-Type -OutputType ConsoleApplication -OutputAssembly "$release\$name" `
        -TypeDefinition 'class Next { static void Main(string[] args) { if (args.Length == 1 && args[0] == "--version") System.Console.WriteLine("99.0.0"); } }'
    $new = (Get-FileHash "$release\$name").Hash
    Set-Content -Encoding ascii "$release\SHA256SUMS" "$($new.ToLower())  $name"
    $env:LTF_SHOT = $env:LTF_SHOT_WINDOW = $null
    $env:LTF_DATA = "$work\data"
    $env:LTF_UPDATE_URL = $url
    $running = Start-Process "$dir\$bin.exe" -PassThru -RedirectStandardError "$work\log.txt"
    $updated = $false
    for ($i = 0; $i -lt 120 -and -not $updated; $i++) {
        Start-Sleep -Milliseconds 500
        # Reading the file would keep the game from replacing it.
        $updated = (Get-Item "$dir\$bin.exe" -ErrorAction SilentlyContinue).Length -eq (Get-Item "$release\$name").Length
    }
    if (-not $updated) { Get-Content "$work\log.txt" }
    Assert $updated 'the game did not update itself'
    Assert ((Get-FileHash "$dir\$bin.exe").Hash -eq $new) 'the update is not the released file'
    Assert (-not $running.HasExited) 'the game did not keep running'
    Stop-Game $running
    $env:LTF_DATA = $env:LTF_UPDATE_URL = $null

    '== Update'
    $env:LTF_NO_START = '1'
    Invoke-RestMethod "$url/install.ps1" | Invoke-Expression
    Assert ((Get-FileHash "$dir\$bin.exe").Hash -eq $hash) 'the installed game is not the packaged one'
    Assert (-not (Test-Path "$dir\*.new")) 'the update left files behind'

    '== An update while the game runs must say so and change nothing'
    $env:LTF_SHOT = "$work\never.png"
    $env:LTF_SHOT_FRAMES = '1000000'
    $running = Start-Process "$dir\$bin.exe" -PassThru
    Start-Sleep -Seconds 2
    Assert (-not $running.HasExited) 'the game did not keep running'
    $message = ''
    try { Invoke-RestMethod "$url/install.ps1" | Invoke-Expression } catch { $message = "$_" }
    Stop-Game $running
    Assert ($message -like '*is running*') "updating a running game said: $message"
    Assert ((Get-FileHash "$dir\$bin.exe").Hash -eq $hash) 'the running game was changed'

    '== Uninstall, the way Settings > Apps does it'
    $command = (Get-ItemProperty $entry).QuietUninstallString
    $code = (New-Object -ComObject WScript.Shell).Run($command, 0, $true)
    Assert ($code -eq 0) "the uninstaller failed with code $code"
    Assert (-not (Test-Path $dir)) "$dir is still there"
    Assert (-not (Test-Path $shortcut)) 'the shortcut is still there'
    Assert (-not (Test-Path $entry)) 'the Apps entry is still there'
    'All good'
}
finally {
    $env:LTF_BASE_URL, $env:LTF_SHOT, $env:LTF_SHOT_WINDOW, $env:LTF_SHOT_FRAMES, $env:LTF_NO_START, $env:LTF_DATA, $env:LTF_UPDATE_URL = $saved
    # Stop-Job would wait two minutes for the blocked listener, so ask it to finish.
    try { Invoke-WebRequest -UseBasicParsing "$url/stop" | Out-Null } catch { } # 404
    Wait-Job $server -Timeout 10 | Remove-Job
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
