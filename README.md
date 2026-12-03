<div align="center">

<img src="assets/icon-256.png" width="110" alt="Nothing icon" />

# Nothing

Search file and folder names on Windows as you type.

<img src="https://img.shields.io/badge/Rust-2021-e11d48?style=flat-square" alt="Rust 2021" />
<img src="https://img.shields.io/badge/version-1.0.4-2b2d34?style=flat-square" alt="Version 1.0.4" />
<img src="https://img.shields.io/badge/Windows-x64-2b2d34?style=flat-square" alt="Windows x64" />
<img src="https://img.shields.io/github/last-commit/projectGloria/Nothing?style=flat-square&color=e11d48" alt="Last commit" />

<br /><br />

<img src="assets/banner.svg" alt="Nothing with raw NTFS indexing, live USN updates, and folder-scoped search" width="100%" />

<br /><br />

[Features](#features) • [Screenshots](#screenshots) • [How it works](#how-it-works) • [Installation](#installation) • [Usage](#usage) • [Configuration](#configuration) • [Troubleshooting](#troubleshooting)

</div>

## About

Nothing pairs a native Win32 search window with a local Rust indexing service. The service reads the NTFS Master File Table (MFT) on fixed drives with drive letters and follows the USN change journal. The GUI sends queries over a local named pipe. Installing the service requires elevation so it can read raw volumes as LocalSystem. Search results may include names of items your account cannot open.

## Features

- **Live file and folder search** updates as you type and sorts results by name, path, size, or modification date.
- **Query filters** combine phrases, wildcards, extensions, boolean operators, and case-sensitive or path-based matching.
- **Folder-scoped search** opens from a folder or drive's Explorer context menu after service installation.
- **Windows file actions** include opening items, revealing them in Explorer, copying paths, and dragging files out of the results.
- **Display options** include a details list, three icon sizes, and System, Light, Dark, and Black themes.

## Screenshots

<p align="center">
  <img src="assets/screenshot-main.png" alt="Nothing in dark mode filtering sample files by PNG extension" width="720" />
  <br />
  <em>The details view shows the name, folder, size, and modification date for each match.</em>
</p>

## How it works

```mermaid
flowchart LR
    A["NTFS Master File Table"] --> C["In-memory index"]
    B["USN change journal"] --> C
    D["Index snapshot"] -->|"Restore on startup"| C
    C -->|"Save periodically"| D
    E["Win32 search window"] -->|"Query over named pipe"| F["Rust search engine"]
    C --> F
    F -->|"Result count and requested rows"| E
```

The service uses parallel matching with `memchr` for substring search. The Win32 virtual list requests rows as needed, and the pipe client runs on a worker thread.

## Installation

The per-user GitHub installer ships the search window. For a fresh setup with the indexing service, build from source or build the legacy installer below. [GitHub Releases](https://github.com/projectGloria/Nothing/releases)

### Build and install the service

Use Windows x64 with Rust's MSVC toolchain and the Visual Studio C++ build tools with a Windows SDK.

```powershell
git clone https://github.com/projectGloria/Nothing.git
cd Nothing
cargo build --release
.\target\release\Nothing.exe --install
```

Approve the UAC prompt. The installer copies `Nothing.exe` and `nothing-svc.exe` into Program Files, registers and starts **Nothing Index**, and adds a tray launch at sign-in. To remove the service and its index, use **Tools → Uninstall** from the installed app.

### Build the legacy installer

With the Windows SDK's `makeappx.exe` installed, run the build script. It bundles the binaries and the Windows 11 Explorer context-menu package.

```powershell
.\build-installer.cmd
.\target\release\nothing-setup.exe
```

The setup accepts `/S` for silent installation and still requires elevation.

## Usage

Open Nothing from Start or press <kbd>Win</kbd> + <kbd>Alt</kbd> + <kbd>Space</kbd>. Closing the search window hides it in the notification area. In Explorer, choose **Nothing** on a folder or drive, or open that scope with the built client.

```powershell
.\target\release\Nothing.exe --folder "C:\Users\you\Documents"
```

### Search syntax

| Query | Matches |
| --- | --- |
| `project rust` | Names containing both terms in any order |
| `cargo \| rustc` | Names containing either term. OR binds tighter than AND. |
| `"release notes" !draft` | Names containing the phrase, excluding names containing `draft` |
| `log_????.txt` | Whole names matching the wildcard pattern |
| `ext:jpg;png;webp` | Files with any of the listed extensions |
| `!video` | Files with recognized video extensions. Use `!"video"` to exclude the word. |
| `file:config` or `folder:src` | Files or folders matching the term |
| `case:README` | Names containing `README` with that capitalization |
| `path:Documents` | Full paths containing `Documents`. A backslash in a term also enables path matching. |
| `:dupe` | Files sharing both a filename and an exact byte size |
| `:dupe:name` | Files sharing a filename, including the extension, ignoring case |
| `:dupe:size` | Files sharing an exact byte size |

Duplicate searches return every file in a matching group. Add a suffix to a filtered search, such as `ext:jpg :dupe:size`, to look for groups within those results. These modes compare indexed names and sizes without reading file contents.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| <kbd>Tab</kbd> | Switch between search and results |
| <kbd>Enter</kbd> | Focus the results from the search box or open a result from the list |
| <kbd>Ctrl</kbd> + <kbd>Enter</kbd> | Reveal the selected item in Explorer |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> | Copy selected full paths as text |
| <kbd>Ctrl</kbd> + <kbd>I</kbd> / <kbd>Ctrl</kbd> + <kbd>U</kbd> | Toggle Match Case / Match Path |
| <kbd>Esc</kbd> | Clear the query or hide the window when the query is empty |
| <kbd>F5</kbd> | Rerun the current search |

### Benchmark a directory without elevation

```powershell
cargo run --release -p nothing-svc -- --walk "C:\Users\you\Documents" --bench "*.pdf"
```

## Configuration

Nothing stores window position and size, column widths, search toggles, sort order, and display preferences in `%APPDATA%\Nothing\settings.ini`. Choose the theme under **Tools → Theme** and the list layout under **View**. When the theme follows Windows, `NOTHING_THEME=light` or `NOTHING_THEME=dark` overrides the Windows preference.

The default hotkey is stored as follows.

```ini
[hotkey]
modifiers=9
key=32
```

Add the modifier values for the combination you want (Alt = 1, Ctrl = 2, Shift = 4, Win = 8). The `key` is a Windows virtual-key code, with 32 for Space. Restart Nothing after editing the hotkey. The service stores its index snapshot in `%ProgramData%\Nothing\index.bin`.

## Troubleshooting

- **Indexing service missing or stopped** — Open **Tools → Install / Repair Indexing Service** from the source-built client with `nothing-svc.exe` beside it, or run the legacy installer. Approve the elevation prompt. The service log is at `%ProgramData%\Nothing\service.log`.
- **A drive is missing from results** — Check that it is a fixed NTFS volume with a drive letter. The default service indexes only those volumes.
- **The Explorer command is missing on Windows 11** — Look under **Show more options** for the classic **Nothing** command. The compact menu requires successful registration of the package bundled by the legacy installer.
- **A manual MFT scan fails** — Run `cargo run --release -p nothing-svc -- --scan C:` from an elevated PowerShell window on an NTFS drive.

Released under the [MIT License](LICENSE).
