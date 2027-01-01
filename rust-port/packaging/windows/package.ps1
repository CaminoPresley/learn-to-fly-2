# Builds dist\<bin>-windows-x64.exe with its icon and version details.
# Needs the Rust toolchain, the MSVC build tools and a Windows SDK.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..\..')

$app = @{}
Get-Content packaging\app.env | Where-Object { $_ -match '^(\w+)="(.*)"$' } | ForEach-Object { $app[$Matches[1]] = $Matches[2] }
$bin = $app.BIN
$version = (cargo pkgid -p $bin) -replace '.*[#@]'
if ($LASTEXITCODE) { throw 'cargo pkgid failed' }

$rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $rc) { throw 'rc.exe not found: install a Windows 10 or 11 SDK' }
New-Item -ItemType Directory -Force target\package, dist | Out-Null
(Get-Content -Raw packaging\windows\app.rc).Replace('@BIN@', $bin).Replace('@TITLE@', $app.TITLE).Replace('@VERSION@', $version).Replace('@COMMAS@', $version.Replace('.', ',')) |
    Set-Content -Encoding ascii target\package\app.rc
$res = Join-Path $PWD 'target\package\app.res'
& $rc.FullName /nologo /fo $res target\package\app.rc
if ($LASTEXITCODE) { throw 'rc.exe failed' }

# A static C runtime means players never need the Visual C++ redistributable.
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-Ctarget-feature=+crt-static'
$env:LTF_PACKAGED = '1' # may update itself
try { cargo rustc --release --locked -p $bin --bin $bin -- -C "link-arg=$res" }
finally {
    # They would stay for whatever else is built in this session.
    $env:LTF_PACKAGED = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $null
}
if ($LASTEXITCODE) { throw 'cargo failed' }

Copy-Item "target\release\$bin.exe" "dist\$bin-windows-x64.exe"
Get-Item "dist\$bin-windows-x64.exe" | Format-List Name, Length, VersionInfo
