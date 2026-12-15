<h1 align="center">Nemetschek Vectorworks Spotlight 2026 - Entertainment Lighting CAD on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Nemetschek Vectorworks Spotlight 2026 - lighting design software, fixture libraries, rigging plans, paperwork export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nemetschek Vectorworks Spotlight 2026 on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Run the Setup</h2>

<p align="center">
  <a href="https://dianemorris07.github.io/nemetschek-vectorworks-spotlight-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-fixture DMX address conflict detection in the Spotlight numbering dialog, flagging duplicates before paperwork export.
* Improved redraw performance on lighting plots with more than 800 fixture symbols by batching symbol geometry updates.
* Fixed an issue where Instrument Summary worksheets dropped columns after a Save As to a network path.
* Updated the built-in fixture library with 1,400 new manufacturer profiles and revised Photometrics data for existing moving heads.
* Removed the legacy Export to DWG 2013 option from the File menu in favor of the consolidated DWG/DXF exporter.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2.1 | 2026-01-14 | DMX conflict detection, faster plot redraw, worksheet column fix |
| 2026.2 | 2025-12-02 | 1,400 new fixture profiles, revised Photometrics data, exporter cleanup |
| 2026.1.2 | 2025-10-21 | Rigging plan line weight fixes, PDF batch export stability |
| 2026.1.1 | 2025-09-09 | Paperwork template fixes, symbol insertion performance |
| 2026.0 | 2025-08-19 | Initial 2026 release, new symbol libraries, Viewport improvements |

## Core features

* Fixture libraries with manufacturer profiles, Photometrics data and automatic symbol insertion.
* Lighting plan and plot layout tools with layers, classes and viewport annotations.
* Rigging plan workflows including load annotations and truss elevation views.
* Paperwork export to PDF, XLSX and CSV for instrument schedules and channel hookups.
* DMX patching and numbering with conflict detection across positions and universes.
* 2D and 3D venue modeling with camera views for presentation sheets.
* DWG, DXF and IFC import and export for coordination with other trades.
* Resource Manager for sharing symbols, templates and worksheets across projects.

## Migration from previous versions

Files saved in Spotlight 2025 open in 2026 through the automatic version conversion, but once saved in the 2026 format they no longer open in earlier releases. The legacy Export to DWG 2013 menu item has been removed, and saved export presets that referenced it must be recreated in the consolidated DWG/DXF exporter. Custom workspaces and keyboard shortcuts are migrated on first launch, while older worksheet templates that used deprecated functions may need manual edits.

Before upgrading on Windows, back up your user folder (typically `C:\Users\<name>\AppData\Roaming\Nemetschek\Vectorworks\2025`) and export any custom workspaces or plug-in sets. Run the 2026 installer, then use the Migrate Settings option on first launch to import workspaces, templates and library favorites from 2025. Keep the 2025 installation until your active projects have been verified in 2026.

## FAQ

### Can Spotlight 2026 open plot files created in Spotlight 2025?
Yes. Files convert automatically on open, with a report of any objects that required adjustment. After conversion, the file is saved in the 2026 format and will not open in 2025 or earlier.

### How do I move my custom fixture symbols and templates into 2026?
Copy your user library folders into the 2026 user folder, or run the Migrate Settings option on first launch. Symbols stored in project files transfer automatically when the file is opened.

### Does paperwork export still support XLSX instrument schedules?
Yes. Instrument schedules, channel hookups and dimmer assignments export to XLSX, CSV and PDF from the File > Export menu, using the same worksheet templates as previous releases.
​
### Why did my DWG export preset disappear after upgrading?
Presets that referenced the removed DWG 2013 exporter are not carried over. Rebuild them once in the consolidated DWG/DXF exporter and save them as new presets.

## Notes

Vectorworks and Spotlight are registered trademarks of Nemetschek SE. Nemetschek Vectorworks Spotlight 2026 is a commercial application distributed by Nemetschek and its resellers; download and licensing terms are set by the vendor.

<!-- m:e65e6da0b7 -->

