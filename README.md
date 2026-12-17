<p align="center">
  <img src="assets/icon.png" width="112" alt="Balai logo">
</p>

<h1 align="center">Balai</h1>

<p align="center">
  Free up space and properly uninstall software on Windows.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.6.1-8298ff" alt="Version 0.6.1">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-3742aa" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/language-English%20%7C%20French-763ea6" alt="English and French">
</p>

<p align="center">
  <a href="../../releases/latest"><strong>Download the latest release</strong></a>
</p>

![Map of all drives](docs/map.png)

Balai is a maintenance tool for everyday Windows users. It shows what fills your drives, removes what is no longer needed, and cleans up after software that uninstalls badly. It explains what it does in plain language, and asks before deleting anything.

It runs entirely on your PC. It goes online only to ask GitHub for the latest version number, when it opens or when you click "Check for updates", and it sends nothing about your files.

## Features

| Page | What it does |
| --- | --- |
| **Clean up** | Removes temporary files, browser caches, crash reports and game graphics caches, on every internal drive. |
| **Disk usage** | Shows where the space went, with advice for each place, and lists your biggest files. |
| **What grew** | Remembers the size of your folders at each scan, then shows what grew or shrank since a previous one. |
| **Quick scan** | Reads the drive's own list of files instead of opening every folder one by one, which is much faster. Offered on the Home, Disk usage and Map pages. Needs administrator rights and an NTFS drive; without them, Balai scans folder by folder. |
| **Map** | Displays all your drives as a tree of bubbles. Click to go inside. Links between folders and drives are drawn: click one to see what it is for and where it leads. Broken links are flagged. Animations can be turned off. |
| **Drive health** | Shows the brand, model, serial number, type and size of each drive, with its temperature, wear and time powered on. Warns you when a drive reports that it may fail. |
| **Duplicate files** | Finds files with strictly identical contents, even across drives. Likely backups are never selected for you, and files that several sound packs, projects or games each need are set aside. |
| **Move a folder** | Sends a big folder to another internal drive and leaves a link in its place, so your apps still find it. The original is deleted only after the copy has been checked. Reversible at any time. |
| **Force delete** | Deletes a file or folder that Windows refuses to delete: closes the programs using it, then moves it to the Recycle Bin. Also available by right-clicking in File Explorer. |
| **Uninstall** | Runs the software's own uninstaller, then looks for what it left behind. Can also do without an uninstaller that is missing or broken. Microsoft Store apps are included. |
| **Leftover apps** | Finds software that is gone but still listed by Windows. This is a tab of the Uninstall page. |
| **Startup apps** | Chooses which apps open with Windows. Reversible at any time. |

The interface is available in English and French, in dark and light colours, with adjustable text size.

![Uninstall page](docs/uninstall.png)

![Drive health page](docs/drives.png)

![Map with the light theme](docs/map-light.png)

## Installation

Balai requires 64-bit Windows 10 or 11. Two downloads are available on the [releases page](../../releases/latest):

- **`Balai-Setup-x.y.z.exe`**: the installer. It does not need administrator rights.
- **`Balai-x.y.z-portable.zip`**: extract it and run `balai.exe`. Nothing to install.

The program is not code-signed, so Windows SmartScreen may show a warning the first time. You can check your download against `SHA256SUMS.txt`:

```powershell
Get-FileHash .\Balai-Setup-0.6.1.exe
```

## Safety

- Nothing is deleted without confirmation. Buttons that delete for good are red; those you can undo are purple.
- Duplicates, big files and software leftovers go to the Recycle Bin. **Two exceptions delete for good: the Clean up page, and the data of Microsoft Store apps.**
- Moving a folder copies it, compares every file, then replaces the original with a link. If the power goes out halfway, Balai restores the folder the next time it opens.
- One copy of each duplicate is always kept, and a file that changed since the search is left alone.
- Registry entries are saved as `.reg` files in `%LOCALAPPDATA%\Balai\Sauvegardes` before they are removed. Double-click one to restore it. Scheduled tasks are saved as `.xml` files.
- Symbolic links and junctions are never followed, and online-only OneDrive files are not downloaded.
- Drivers are reported but never removed.
- Force delete asks programs to close before stopping any of them, never stops a part of Windows, and refuses to delete Windows itself, a whole drive or your main folders.

There is no general registry cleaner and no "PC booster": the gain is negligible and the risk is real.

To show what grew, Balai keeps the names and sizes of your larger folders in `%LOCALAPPDATA%\Balai\Historique`. This stays on your PC and can be erased from the Settings page.

## How uninstalling works

For Microsoft Store apps, Windows does all the work. For the others:

1. Balai notes the shortcuts, startup entries and folder of the program.
2. It runs the publisher's uninstaller and waits for it to finish.
3. It shows what remains, in two groups:
   - **Certain**: services, scheduled tasks, firewall rules, file types and components that point to the program's folder.
   - **To check**: files and folders stored elsewhere that carry the program's name or its publisher's signature. None of them is selected in advance.

Software installed for every account requires administrator rights: Balai restarts itself, then returns to the confirmation.

## Known limits

- This is an early release. Back up important files before removing software. The steps that require administrator rights have had little testing so far.
- Removing Microsoft Store apps is new and has had little testing. The Microsoft Store itself and the parts other apps rely on are not offered.
- Drive health relies on what the drive reports. Many USB sticks and external drives report nothing, and a healthy drive can still fail without warning.
- Balai cannot know for sure whether a duplicate is useful. It sets aside files that look needed in several places, so a real duplicate in an unusual format may be among them.
- Move a folder is new and has had little testing: try it with a small folder first. It refuses installed software, app settings, OneDrive and your main folders. A moved folder takes the access rights of its new drive, so other accounts on the PC may be able to open it.
- Force delete cannot release a file that Windows itself has loaded. Restart the PC, then try again.
- On Windows 11, the right-click entry is under "Show more options".
- Quick scan is new and has had little testing. It only reads the drive, and falls back to the usual scan if anything looks wrong. A file changed in the last few seconds may be missed.
- Network and USB drives are not included in the overall scan.
- Folder sizes are the sums of file sizes. `C:\Windows` is overestimated, because it shares files through hard links.

## Building from source

You need a recent stable [Rust](https://rustup.rs) toolchain and the Visual Studio C++ build tools.

```powershell
cargo run --release
cargo test --release -- --test-threads=1
```

The program is written with [egui](https://github.com/emilk/egui). `src/engine` holds the logic, `src/views` has one file per page, and `src/lang/english.rs` holds the translations. Code comments are in French.

To build the installer and the portable archive, install [Inno Setup](https://jrsoftware.org/isinfo.php) and run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\release.ps1 -Iscc "C:\path\to\ISCC.exe"
```

## License

Balai is available under the [MIT License](LICENSE).

## Credits

The interface uses [Inter](https://rsms.me/inter/), distributed under the SIL Open Font License. The licences of all third-party components are included with each download.
