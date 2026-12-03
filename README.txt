# QuickGrid by Zonium

A lightweight, customizable grid control panel for REAPER, designed to improve workflow by providing instant access to grid divisions without navigating through menus.

## Latest Stable Release — v0.8.0

QuickGrid is now developed entirely in **Lua**, using REAPER's native ReaScript API.

The project was originally developed as a native DLL extension. However, due to interface integration, compatibility, and theme-related limitations, development transitioned to Lua, resulting in a more flexible, reliable, and customizable tool.

The original DLL source code remains available in this repository for reference. Experimental DLL builds can also be found in the **Actions** section.

**For regular use, downloading the Lua version from the Releases section is strongly recommended.**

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

## Installation

1. Download the **QuickGrid v0.8.0 ZIP** from the **Releases** section.
2. Extract the ZIP file.
3. Move the entire QuickGrid folder into your REAPER `Scripts` directory.
4. Make sure both Lua files remain inside the same folder:

   ```
   REAPER/
   └── Scripts/
       └── QuickGrid/
           ├── QuickGrid_v0.8.0.lua
           └── QuickGrid_Appearance_v0.8.0.lua
   ```

5. Open REAPER.
6. Open the Action List by pressing `?`.
7. Select **New action → Load ReaScript**.
8. Load `QuickGrid_v0.8.0.lua`.
9. Select the script and click **Run**.

You only need to register the main QuickGrid script. The appearance settings script is loaded automatically when required.

**Do not separate the two Lua files.**

## Customization

Right-click the QuickGrid interface and select **Appearance Settings** to customize its appearance.

All visual changes are applied in real time and saved automatically.

QuickGrid can also be docked anywhere within REAPER, allowing it to become part of your existing workspace.

## Requirements

- REAPER.
- No SWS Extension required.
- No ReaImGui required.
- No ReaPack required.
- No additional dependencies.

## Download

| Version | Technology | Status |
|---|---|---|
| v0.8.0 | Lua / ReaScript | Stable — Recommended |
| Legacy builds | Native DLL / Rust | Experimental — Discontinued |

The stable Lua version is available in the **Releases** section as a ZIP package containing both required scripts.

Legacy DLL builds remain available through GitHub Actions for archival and development purposes.

## Credits

Developed by **Zonium**.

Built for REAPER users who value simplicity, customization, and efficient workflows.
