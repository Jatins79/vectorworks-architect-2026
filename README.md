<h1 align="center">Vectorworks Architect 2026 - BIM and Architectural Design Suite on Windows 10/11</h1>

<p align="center"><i>A single-file BIM authoring environment for architects, drafters and interior designers working on Windows 10/11. This page documents system requirements, configuration paths, workspace settings, shortcuts, command-line switches and known Windows-specific issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-23a5d5?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vectorworks Architect 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://jatins79.github.io/vectorworks-architect-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Vectorworks Architect 2026 is a Windows desktop application for architectural drafting and building information modeling. It maintains a single coordinated design file from which plans, sections, schedules and presentation sheets are derived.

### What It Does

The application combines 2D drafting tools with a parametric 3D building model. Walls, slabs, roofs, stairs and windows carry data records that feed schedules and worksheets, so edits to geometry propagate into documentation without a separate export step. Sheet layers, viewports and section viewports all reference the same model.

### Who It Is For

Architectural practices, sole-practitioner architects, interior designers and drafting technicians who need coordinated construction documents from a single model file. Familiarity with layer and class conventions, viewport workflows and worksheet formulas is assumed for advanced tasks.

### What Ships in the Build

The installer delivers the Vectorworks Architect application, the Resource Manager library, default templates, the Vectorworks Script Editor, and the helper executable used for batch operations and workspace migration.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | Intel Core i5 or AMD Ryzen 5, 2.5 GHz | Intel Core i7/i9 or AMD Ryzen 7/9, 3.5 GHz+ |
| RAM | 16 GB | 32 GB or more for large BIM models |
| GPU / display | 2 GB VRAM, DirectX 11, 1920x1080 | 4 GB+ VRAM, DirectX 12, 2560x1440 or higher |
| Storage | 20 GB free on SSD | 40 GB free NVMe SSD |
| BIM model size | Up to ~500 MB VWX file | 1 GB+ VWX files with referenced layers |

## Key Features

* **Unified BIM model**, stores walls, slabs, roofs and stairs as parametric objects with embedded data records that drive schedules.
* **Sheet layer viewports**, generates plan, section, elevation and detail viewports from the model at configurable scales.
* **Worksheet and schedule engine**, builds door, window, room and finish schedules by querying object records with formula cells.
* **Section viewports**, cuts live section geometry from the model and updates when the design changes.
* **Resource Manager**, shares symbols, hatches, gradients and templates across files and workgroup folders.
* **Vectorworks Script Editor**, runs Python and VectorScript routines against the open document for repetitive tasks.
* **Data visualization**, assigns graphic attributes to objects based on record field values for analysis drawings.
* **Reference and workgroup files**, links external VWX files as read-only references so multi-discipline models stay coordinated.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\Nemetschek\Vectorworks\2026\` | User preferences, workspace files, saved settings |
| `%APPDATA%\Nemetschek\Vectorworks\2026\Workspaces\` | Custom workspace XML files including keyboard mapping |
| `%LOCALAPPDATA%\Nemetschek\Vectorworks\2026\` | Per-user cache, recent file list, thumbnail cache |
| `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\Libraries\` | Shared workgroup libraries and default resources |
| `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\Logs\` | Application and crash logs for support tickets |
| `%USERPROFILE%\Documents\Vectorworks\2026\` | Default location for user templates and saved documents |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Workspace | Architect | Switch in Tools > Workspaces; affects palette layout and shortcuts |
| Auto-save interval | 15 minutes | Adjustable in Preferences > Backup; lower for large models |
| Backup copies kept | 3 | Retained in the backup folder alongside the VWX file |
| Undo levels | 20 | Raising above 50 increases RAM use noticeably |
| Update check | Automatic | Can be set to Manual in Preferences > Online |
| Render cache | Enabled | Disable for low-VRAM GPUs to avoid display artifacts |
| Script execution policy | Confirm each script | Change to trust scripts only from signed workgroup folders |

## Format Comparison

| Format | Native VWX | Open BIM (IFC 4) | DWG/DXF | PDF / DWF |
|--------|-----------|------------------|---------|-----------|
| Round-trip fidelity | Full parametric model | Geometry plus data records, parametric objects flatten | 2D geometry and blocks, no BIM data | Presentation only |
| Approx. file size (100 MB model) | 100 MB | 60-120 MB | 15-40 MB | 5-15 MB |
| Editability in Vectorworks | Full | Read and reference, limited edit of imported objects | Editable 2D | Reference only |
| Best for | Internal design and documentation | Consultant coordination and model exchange | Surveyors and structural base plans | Issuing sheets to clients |
| When to pick | Primary working file | Handoff to engineers, clash review | Import of 2D backgrounds | Deliverables and archives |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Selection tool | X |
| Pan tool | Space (hold) |
| Zoom in / out | Ctrl + + / Ctrl + - |
| Fit to window | Ctrl + Alt + Z |
| Duplicate in place | Ctrl + D |
| Move selection | Ctrl + M |
| Rotate selection | Ctrl + R |
| Create viewport | Ctrl + Shift + V |
| Open Resource Manager | Ctrl + Shift + R |
| Toggle snap to grid | Ctrl + Shift + G |
| Save and revert to last backup | Ctrl + Alt + S |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-open` | `<path.vwx>` | Launch Vectorworks and open the specified document |
| `-runscript` | `<path.py or .vss>` | Execute a script against the opened document then exit |
| `-export` | `<ifc\|dwg\|pdf>` | Export the active document to the named format |
| `-out` | `<path>` | Output path for the `-export` result |
| `-batch` | `(none)` | Suppress UI dialogs for unattended runs |
| `-workspace` | `<name>` | Load a specific workspace for the session |
| `-norestore` | `(none)` | Skip restoring the previous session's windows |
| `-log` | `<level>` | Set log verbosity: `error`, `warn`, `info`, `debug` |

```bash
Vectorworks.exe -batch -open "C:\Projects\House_A.vwx" -runscript "C:\Scripts\export_sheets.py" -export pdf -out "C:\Out\House_A.pdf"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Invalid argument or missing file |
| 2 | Document failed to open |
| 3 | Script error during execution |
| 4 | Export failed or target path unwritable |

## Troubleshooting

### Viewports render blank after opening a large file

Sheet layer viewports show empty frames while the model is still resolving references.

1. Check the Navigation palette for unresolved reference files and relink them.
2. Run Tools > Purge Unused Objects to remove orphaned geometry.
3. Set View > Rendering to Wireframe, then re-render each viewport.
4. Disable the render cache in Preferences if the blank frames persist after a restart.

### Scripts fail with a permissions error

The Script Editor refuses to run a Python file located on a network share.

1. Confirm the workspace's script execution policy allows the source folder.
2. Copy the script to `%USERPROFILE%\Documents\Vectorworks\2026\Scripts` and rerun.
3. Verify the file is not marked as blocked in its Properties panel (Unblock).
4. Re-run with the `-log debug` switch from the command line to capture the exact failure.

### Workspace and shortcuts reset after an update

Custom key mappings revert to defaults following a patch install.

1. Back up `%APPDATA%\Nemetschek\Vectorworks\2026\Workspaces\` before updating.
2. Restore the custom workspace XML from the backup into the same folder.
3. Reload via Tools > Workspaces > Edit Workspaces.
4. Confirm the workspace name in Preferences > Session matches the file name.

### DWG import arrives at the wrong scale

Imported survey or base plans come in at an unexpected unit scale.

1. Note the source drawing's units before importing.
2. In the import dialog, set the unit override explicitly rather than relying on detection.
3. Enable "Scale by units" so geometry scales to the document's base unit.
4. Verify against a known dimension, then adjust the layer scale if needed.

## FAQ

### Does Vectorworks Architect 2026 share the same file format as prior versions?

Yes. The VWX format is compatible across 2026 and recent earlier releases, but files saved in 2026 use a newer internal schema. Older releases cannot open 2026-saved files, so keep a copy in the earlier version's format when handing off to studios on prior builds.

### Can I publish sheets as PDF without opening the full application?

The helper executable supports headless export via `-batch -export pdf`, which is intended for scheduled server-side publishing. It still requires a valid license on the machine running the job.

### How do workgroup libraries differ from project-shared templates?

Workgroup libraries live under `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\Libraries` and are read-only for the studio. Project templates are ordinary VWX files stored in a shared folder that each user opens directly, so they can be edited and saved per project.

## Notes

Vectorworks and Architect are trademarks of Nemetschek Group. This page documents version 2026 for Windows 10/11 only; behavior in other releases or on macOS may differ.