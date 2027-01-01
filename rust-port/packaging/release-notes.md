## Play

| System | Download | Then |
| --- | --- | --- |
| Windows 10 or 11 | `learn-to-fly-2-windows-x64.exe` | Double-click it. If SmartScreen appears, choose **More info**, then **Run anyway**. |
| macOS 11 or later | `learn-to-fly-2-macos-universal.zip` | Unzip it, move the app to Applications and open it. macOS blocks it once: go to **System Settings > Privacy & Security** and choose **Open Anyway**. |
| Linux x64, Ubuntu 22.04 or newer (glibc 2.35) | `learn-to-fly-2-linux-x64.tar.gz` | Double-click it to extract, then open the `learn-to-fly-2` folder and double-click the game. |

The builds are not signed with a paid certificate, which is why Windows and macOS ask first. The terminal installer avoids both prompts and adds a launcher entry:

```sh
# macOS or Linux
curl -fsSL https://raw.githubusercontent.com/CaminoPresley/learn-to-fly-2/main/rust-port/install.sh | sh
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/CaminoPresley/learn-to-fly-2/main/rust-port/install.ps1 | iex
```

The game installs new versions by itself. To decide yourself, turn off **Automatic updates** in its options.

`SHA256SUMS` lists the checksum of every download.

Learn to Fly 2 is by Light Bringer Games. This is an unofficial port, shared under the [LBG-NCNC License v1.0](https://github.com/CaminoPresley/learn-to-fly-2/blob/main/LICENSE.md).
