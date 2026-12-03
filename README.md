# QuickGrid by Zonium

![Release](https://img.shields.io/badge/Release-v0.8.0-blue?style=flat-square)
![Language](https://img.shields.io/badge/Language-Lua-000080?style=flat-square&logo=lua)
![Status](https://img.shields.io/badge/Status-Stable-brightgreen?style=flat-square)
![DAW](https://img.shields.io/badge/DAW-REAPER-orange?style=flat-square)
![Dependencies](https://img.shields.io/badge/Dependencies-None-brightgreen?style=flat-square)
![Platform](https://img.shields.io/badge/Tested_on-Windows-0078D4?style=flat-square)

**A lightweight, customizable, and dockable grid control panel for REAPER.**

QuickGrid provides instant access to grid divisions, allowing you to focus on your workflow without navigating through menus.

---

## Latest Stable Release — v0.8.0

QuickGrid is now developed entirely in **Lua**, using REAPER's native ReaScript API.

The project was originally developed as a native DLL extension using Rust. However, due to interface integration, compatibility, and theme-related limitations, development transitioned to Lua, resulting in a more flexible, reliable, and customizable tool.

The original DLL source code remains available in this repository for reference. Experimental DLL builds can also be found in the **Actions** section.

> The Lua version is the official, stable, and recommended version of QuickGrid. Download the ZIP package from the Releases section.

## Features

- Instant access to grid divisions.
- Triplet grid support.
- Floating and dockable interface.
- Responsive layout.
- Automatic adaptation to REAPER's active theme.
- Customizable interface colors.
- Adjustable font size.
- Adjustable button spacing.
- Adjustable button corner radius.
- Fit and Stretch layout modes.
- Independent appearance settings window.
- Real-time appearance customization.
- Optional automatic startup with REAPER.
- Persistent preferences and window position.
- No external dependencies.

---

## Installation

1. Download the **QuickGrid v0.8.0 ZIP** from the Releases section.
2. Extract the ZIP package.
3. Open REAPER and select **Options → Show REAPER resource path in explorer/finder**.
4. Locate the `Scripts` directory.
5. Move the entire QuickGrid folder into the `Scripts` directory, keeping both Lua files together.

Your folder structure should look like this:

```
REAPER/
└── Scripts/
    └── QuickGrid/
        ├── QuickGrid_v0.8.0.lua
        └── QuickGrid_Appearance_v0.8.0.lua
```

6. Open the REAPER Action List by pressing `?`.
7. Select **New action → Load ReaScript**.
8. Load `QuickGrid_v0.8.0.lua`.
9. Select the script and click **Run**.

**Important:** You only need to register the main QuickGrid script. The appearance settings script is loaded automatically when required.

Do not separate the two Lua files.

## Customization

Right-click the QuickGrid interface and select **Appearance Settings**.

You can customize:

- Button colors.
- Active button color.
- Background color.
- Text color.
- Font size.
- Button spacing.
- Corner radius.
- Fit or Stretch layout.

All visual changes are applied in real time and saved automatically.

## Docking

QuickGrid can operate as an independent floating window or be docked directly into REAPER's workspace.

Resize and position the panel according to your preferred workflow.

## Automatic Startup

Enable the automatic startup option from QuickGrid's context menu to launch it automatically whenever REAPER starts.

---

## Requirements

- REAPER.
- No SWS Extension required.
- No ReaImGui required.
- No ReaPack required.
- No additional dependencies.

## Available Versions

| Version | Technology | Status |
|---|---|---|
| v0.8.0 | Lua / ReaScript | Stable — Recommended |
| Legacy builds | Rust / DLL | Experimental — Discontinued |

The official Lua version is available in **Releases** as a ZIP package containing both required scripts.

Legacy DLL builds remain available through GitHub Actions for archival and development purposes.

---

## Credits

Developed by **Zonium**.

Made for the REAPER community.

**Less clicking. More creating.**
