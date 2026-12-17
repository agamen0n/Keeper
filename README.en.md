<div align="center">

  <p>
    <a href="README.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs-74C69D?style=for-the-badge&labelColor=0d1117&logo=googletranslate&logoColor=white" alt="Leia este README em português" /></a>
  </p>

  <img src="assets/icon.jpg" alt="Keeper icon" width="128" height="128" />

  <h1>Keeper</h1>
  <h3>Texts, tables, images and files always at hand — offline and portable.</h3>

  <p>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-1.2.0-6E8BFF?style=for-the-badge&labelColor=0d1117" alt="Version 1.2.0" /></a>
    <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&labelColor=0d1117&logo=windows&logoColor=white" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Rust-edition%202021-DEA584?style=for-the-badge&labelColor=0d1117&logo=rust&logoColor=white" alt="Rust edition 2021" />
    <img src="https://img.shields.io/badge/license-GPLv3-6E8BFF?style=for-the-badge&labelColor=0d1117" alt="GPLv3 license" />
  </p>

  <p>
    <a href="#about">About</a> ·
    <a href="#features">Features</a> ·
    <a href="#file-types">File types</a> ·
    <a href="#how-to-use">How to use</a> ·
    <a href="#data-and-backup">Data and backup</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#building">Building</a> ·
    <a href="#versioning-and-changelog">Changelog</a>
  </p>

  <br>

  <img src="assets/screenshot.png" alt="Keeper window with category tabs, pinned items, a table and an image" width="860" />

</div>

> **Current version:** `1.2.0` · see the [CHANGELOG](CHANGELOG.md).

---

<div align="center">
<h2><a id="about"></a>About</h2>
</div>

**Keeper** is a portable desktop app for Windows made to store what you use all the time: text snippets, tables, images and files. Everything is organized in categories, with one-click copy, search, pinned items and single-file backup.

Built in **Rust** with **egui/eframe**, Keeper runs locally, with no account, no cloud and no telemetry. Data lives in a **SQLite** database next to the executable, so the whole folder can be copied from one computer to another.

<div align="center">

<img src="https://img.shields.io/badge/no%20account-no%20cloud-6E8BFF?style=flat-square&labelColor=0d1117" alt="No account and no cloud" />
<img src="https://img.shields.io/badge/100%25-offline-74C69D?style=flat-square&labelColor=0d1117" alt="100% offline" />
<img src="https://img.shields.io/badge/portable-1%20file-E0A94A?style=flat-square&labelColor=0d1117" alt="Portable: 1 file" />
<img src="https://img.shields.io/badge/data-SQLite-6E8BFF?style=flat-square&labelColor=0d1117" alt="SQLite data" />

</div>

---

<div align="center">
<h2><a id="features"></a>Features</h2>
</div>

- **Category tabs** — create, rename, reorder by dragging and delete categories.
- **Four item types** — text, table, image and file.
- **One-click copy** — click a text, table or image to copy it right away.
- **Files with their own name** — when attaching a file, choose a title/description like other items; the original file name is kept for **Open**/**Save as…**.
- **Files with Open/Save** — click a file and choose **Open** or **Save as…**.
- **Paste from clipboard** — `Ctrl+V` saves text or an image copied from another program.
- **Pin to the top** — mark important items with the star; they appear first.
- **Search per category** — filter items by title or content.
- **Dates and sizes** — each item shows date, time and size in KB/MB.
- **System tray** — close the window and keep Keeper in the tray.
- **Global shortcut** — `Ctrl+Alt+K` shows or hides the window from anywhere.
- **Start with Windows** — optional, enabled in settings.
- **Single instance** — opening the `.exe` again just brings up the existing window.
- **Full backup** — export/import everything in a single `.keeper` file.
- **Portable data** — `KeeperData` folder next to the `.exe`, with automatic migration.
- **Own title bar** — window without the native Windows bar, with drag, minimize, maximize, close and edge resizing.
- **Dark theme** — minimalist interface, Segoe UI typography and dark palette.

> [!TIP]
> Start with the **+ Text**, **Paste** and **Image** buttons at the top. Drag files into the window to attach them all at once.

---

<div align="center">
<h2><a id="file-types"></a>File types</h2>
</div>

The **File** button accepts **any extension**. The program stores the original bytes of the file, without converting or changing them. Some extensions get special handling to make the item more useful:

| Action | Extensions | Result | On click |
|---|---|---|---|
| **Image** | `.png` `.jpg` `.jpeg` `.gif` `.webp` `.bmp` | **IMAGE** item, converted to PNG, with thumbnail | Copies the image |
| **File** | Any file (`.pdf`, `.docx`, `.xlsx`, `.zip`, `.exe`, etc.) | **FILE** item with the original bytes | Opens **Open** / **Save as…** |
| **File** (images) | `.png` `.jpg` `.jpeg` `.gif` `.webp` `.bmp` | **FILE** item with the original image | Opens **Open** / **Save as…** |
| **File** (spreadsheets) | `.csv` `.tsv` | **TABLE** item | Copies as TSV |
| **File** (text/code) | `.txt` `.md` `.json` `.xml` `.yaml` `.yml` `.log` `.ini` `.toml` `.rs` `.py` `.js` `.ts` `.html` `.css` | **TEXT** item | Copies the text |
| **Drag and drop** | Auto detection | Image → image; CSV/TSV → table; text/code → text; others → file | Depends on the type |

> [!NOTE]
> Files larger than **2 MB** are accepted normally, but show a size warning. Keeper does not set a hard extension limit for the **File** button.

> [!WARNING]
> **Open** uses the default Windows program. This includes executables and scripts. Only open files you trust. Keeper only stores the bytes; it does not run anything when you attach it.

---

<div align="center">
<h2><a id="how-to-use"></a>How to use</h2>
</div>

1. **Run `Keeper.exe`.** There is no installer; the program is portable.
2. **Create a category** with the `+` button in the tabs, or use the existing **General** category.
3. **Add items** with the `+ Text`, `Paste`, `+ Table`, `Image` and `File` buttons — or drag files into the window.
4. **Click an item** to copy text/table/image. For files, choose **Open** or **Save as…**.
5. **Pin important items** by clicking the star `☆`. They go to the top of the category.
6. **Use the item's `…` menu** (or right-click the card) to edit, duplicate or delete.
7. **Close the window** to keep Keeper in the tray. Use `Ctrl+Alt+K` to show it again.

### Shortcuts and gestures

| Action | What it does |
|---|---|
| `Ctrl+V` | Pastes text or an image from the clipboard |
| `Ctrl+Alt+K` | Shows/hides the window |
| Click the item | Copies (text/table/image) or opens options (file) |
| Double click | Edits the item (text/table/image) or opens options (file) |
| `☆` / `★` | Pins/unpins the item |
| `…` or right click | Edit, duplicate or delete |
| Drag a tab | Reorders categories |
| Right click a tab | Rename, move or delete the category |
| Drag a file | Attaches to the current category |
| Drag the top strip | Moves the window; double click maximizes or restores |
| Close the window | Keeps Keeper in the tray (if enabled) |

> [!NOTE]
> The `Ctrl+Alt+K` global shortcut depends on Windows allowing the combination to be registered. If another program is already using `Ctrl+Alt+K`, Keeper will not capture the shortcut.

---

<div align="center">
<h2><a id="data-and-backup"></a>Data and backup</h2>
</div>

Keeper writes everything next to the executable, in the `KeeperData` folder:

```text
KeeperData/
├─ keeper.db      # SQLite database with categories and items
├─ settings.json  # application preferences
├─ backups/       # automatic database backups (up to 10)
└─ tmp/           # files extracted temporarily for "Open"
```

- **Portable:** to take your data, copy the `KeeperData` folder together with `Keeper.exe`.
- **Fallback:** if the executable folder is not writable, data goes to `%APPDATA%\Keeper`.
- **Automatic migration:** on startup, Keeper looks for data in known locations and copies the database with the most items, without deleting the original. A `.bak` is created before any replacement.
- **Safety backup:** a copy of the database is also kept in `%APPDATA%\Keeper` when possible.
- **Export/Import:** use the buttons at the top to create a `.keeper` file with the database, images and attached files. When importing, choose **Merge** (adds only what is missing) or **Replace all** (creates an automatic backup first).

> [!TIP]
> To update Keeper, replace only `Keeper.exe` and keep the `KeeperData` folder. To move to another computer, export a `.keeper`, copy the file and import it at the destination.

---

<div align="center">
<h2><a id="installation"></a>Installation</h2>

<p>
  <img src="https://img.shields.io/badge/no%20installer-just%20the%20.exe-6E8BFF?style=for-the-badge&labelColor=0d1117" alt="No installer: just the .exe" />
  <img src="https://img.shields.io/badge/size-~5%20MB-74C69D?style=for-the-badge&labelColor=0d1117" alt="Size about 5 MB" />
</p>

</div>

1. Download `Keeper.exe` from the repository's **Releases** page.
2. Put the executable in a folder where you have write permission (for example, `C:\Keeper`).
3. Run `Keeper.exe`. The `KeeperData` folder will be created automatically.
4. Optional: open **Settings** (`⚙`) to enable **Start automatically with Windows**.

> [!NOTE]
> Because it is an unsigned executable, Windows SmartScreen may show a warning on the first run. Use **More info → Run anyway** only if you trust the source of the file.

---

<div align="center">
<h2><a id="building"></a>Building</h2>
</div>

**Requirements:** Windows 10/11, stable [Rust](https://rustup.rs/) (edition 2021) and the MSVC toolchain.

```bash
git clone https://github.com/agamen0n/Keeper.git
cd keeper
cargo build --release
```

The executable will be generated at `target/release/keeper.exe`. During development, data lives in `target/release/KeeperData`.

SQLite is compiled together with the project (`rusqlite` with the `bundled` feature), so you do not need to install SQLite separately.

---

<div align="center">
<h2><a id="project-structure"></a>Project structure</h2>
</div>

| File | Responsibility |
|---|---|
| `src/main.rs` | Program entry, single instance, database, data migration and eframe window |
| `src/app.rs` | Interface, actions, editors, dialogs, own title bar and resizing |
| `src/model.rs` | `Item`, `Category`, `TableData` and `ItemKind` types |
| `src/db.rs` | SQLite schema, CRUD, ordering and content hash |
| `src/transfer.rs` | `.keeper` export/import and backups |
| `src/clipboard.rs` | Text/image copy and read |
| `src/platform.rs` | Win32 integrations: global shortcut, tray, autostart, folders and file opening |
| `src/tray.rs` | Tray icon and menu |
| `src/settings.rs` | Preferences in `settings.json` |
| `src/theme.rs` | Dark palette, fonts and styles |
| `assets/icon.jpg` | Application icon |
| `assets/screenshot.png` | Screenshot used in the README |
| `dist/` | Ready-to-copy portable version: `Keeper.exe` + `LEIA-ME.txt` |
| `KeeperData/` | Runtime data (do not version) |

---

<div align="center">
<h2><a id="versioning-and-changelog"></a>Versioning and changelog</h2>
</div>

The project follows [Semantic Versioning](https://semver.org/) in the **MAJOR.MINOR.PATCH** format:

| Type of change | Increment | Example |
|---|---|---|
| Bug fix or small visual tweak | **PATCH** | `1.0.1` |
| Compatible new feature | **MINOR** | `1.1.0` |
| Change that breaks previous behavior | **MAJOR** | `2.0.0` |

The canonical version is in `Cargo.toml` (the `version` field). For each change:

1. Update `version` in `Cargo.toml`.
2. Add an entry to [CHANGELOG.md](CHANGELOG.md).
3. Rebuild with `cargo build --release`.

See the [CHANGELOG](CHANGELOG.md) for the full history.

---

<div align="center">
<h2><a id="limitations"></a>Limitations</h2>
</div>

- **Windows** only (the app uses native system APIs).
- No cloud sync, accounts or collaboration.
- Data is stored in local SQLite **without encryption**; protect the `KeeperData` folder on shared computers.
- One window at a time (single instance).
- Large files are accepted, but files above 2 MB show a warning.

---

<div align="center">
<h2><a id="license"></a>License</h2>
</div>

Keeper is distributed under the **GNU General Public License v3.0 (GPL-3.0)**. The full text is in the [LICENSE](LICENSE) file.

In short: you can use, study, share and modify the program. If you distribute a modified version, it must stay under GPL-3.0 and the source code must remain available.

---

<div align="center">

  <sub>Made with Rust, egui/eframe, SQLite, arboard, rfd and tray-icon.</sub>

</div>
