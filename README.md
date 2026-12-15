<h1 align="center">Quixel Bridge - 3D Asset Library Browser for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Quixel Bridge - 3D asset library, Megascans browser, engine export, Blender plugin, Unreal import</i></p>

<p align="center"><img src="./assets/cover.png" alt="Quixel Bridge on Windows, reference page banner" width="100%"></p>

<h2 align="center">Click to Install</h2>

<p align="center">
  <a href="https://svetlanataylor.github.io/quixel-bridge/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added direct export of Megascans 3D assets to Blender 4.2 with automatic material node setup for Principled BSDF.
* Fixed a crash when downloading large 8K texture sets over a connection that drops and resumes.
* Improved thumbnail loading in the Library grid, cutting initial scroll time on large local libraries by roughly half.
* Removed the legacy Unreal Engine 4.26 export target from the engine list.
* Updated the bundled Python runtime to 3.11.9 and bumped the local asset index schema to version 5.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Blender 4.2 export, resumed download fix, faster grid |
| 2026.1 | 2026-01-14 | Material node presets, UE 5.5 target, index schema 5 |
| 2025.4 | 2025-11-06 | Offline library mode, 4K proxy textures, search filters |
| 2025.3 | 2025-09-23 | Batch export queue, plugin auto-update, cache cleanup |
| 2025.2 | 2025-08-05 | Fixed login loop, faster startup, FBX export preset |

## Core features

* Browse the Megascans catalog and your local library from a single grid with search, filters and tags.
* Download assets at 1K, 2K, 4K or 8K resolution, with texture format and LOD chosen per asset.
* Export assets into Blender, Unreal Engine, 3ds Max, Maya, Houdini and Substance Painter.
* Install and update engine plugins from inside the app, including the Blender add-on.
* Manage local disk usage with per-asset cache size, purge controls and a movable library folder.
* Sign in with an Epic Games account and keep download history synced across machines.
* Queue multiple downloads and exports and track progress from the task panel.
* Export FBX, OBJ and glTF files with configurable material and texture packing.

## Migration from previous versions

Version 2026.2 moves the local asset index to schema 5 and relocates the library folder to `C:\Users\<name>\Documents\Quixel Bridge\Library`. Existing downloads are detected on first launch and reindexed in place, but the legacy Unreal Engine 4.26 export target and the old `.bridge` cache format are no longer read. Custom export presets saved under the previous schema are converted automatically; anything referencing the 4.26 target is skipped.

To upgrade, close any running engine, back up the `Quixel Bridge` folder from your Documents directory, then run the 2026.2 installer over the existing installation. After launch, confirm the library path in Settings > Library, let the reindex finish, and reinstall the Blender and Unreal plugins from Settings > Plugins so the new export targets appear.

## FAQ

### Where does Quixel Bridge store downloaded assets on Windows?

By default under `Documents\Quixel Bridge\Library`, in per-asset folders organized by type and resolution. The path can be changed in Settings > Library, and the app moves existing files when you change it.
​
### Can I export Megascans assets without an internet connection?
​
Yes, for anything already downloaded. Offline mode lists your local library only; catalog search and new downloads require a connection and a signed-in Epic Games account.

### Why does my Blender export fail with a missing plugin message?
​
The Blender add-on is versioned with the app. Reinstall it from Settings > Plugins after an update, then restart Blender so the export target registers before you send an asset.

### Can I queue several assets and export them to different engines at once?

Yes. Add assets to the export queue from the context menu, pick a target engine and preset per item, and the task panel runs them in order while you keep browsing.

## Notes

Quixel, Megascans and Bridge are trademarks of Epic Games, Inc. Blender is a trademark of the Blender Foundation. Unreal Engine is a trademark of Epic Games. This page describes the Windows release of Quixel Bridge; asset licensing and account terms are set by Epic Games.

<!-- m:58bacb09f4 -->

