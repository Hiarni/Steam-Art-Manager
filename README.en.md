<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <a href="README.md">Deutsch</a> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <b>English</b>

# Steam Art Manager

**Your own artwork for your Steam library: covers, banners, backgrounds, logos and icons.**

For Windows and Linux · artwork from SteamGridDB or your own files

![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-dea584?logo=rust&logoColor=white)
![License](https://img.shields.io/badge/License-GPL--3.0-f5a623)

[**Changelog**](CHANGELOG.md)

</div>

![Main window of Steam Art Manager](./public/progress-images/v3.20.0/final-ui_v3.20.0.png)

## What it does

- Set artwork for Steam games and non-Steam shortcuts: Capsule, Wide Capsule, Hero, Logo and Icon
- Browse and apply matching artwork from [SteamGridDB](https://www.steamgriddb.com) or upload your own files
- Set the logo position on the hero image
- Filter and sort your games, with the Steam client also by Deck compatibility, Family Sharing and more
- Back up all artwork to a zip and restore it
- Clean out orphaned images
- Refresh the tiles of Start menu and desktop shortcuts

## Usage

1. Start the app and wait for your games to load.
2. Pick a game and choose an image for each art type, or use "Upload Local Art" for a file of your own. Your choices stay in memory until you save, so you can edit many games at once.
3. Save your changes.

### Settings

| Setting | What it is for |
|:--|:--|
| **SteamGrid Api Key** | Needed to see artwork from SteamGridDB. Free: sign in to [SteamGridDB](https://www.steamgriddb.com) with Steam, create a key under *Preferences → API* and paste it here. |
| **Steam Api key** | Optional. Loads your games faster through the Steam Web API. Get a key on the [Steam key page](https://steamcommunity.com/dev/apikey). |
| **Use Steam Client** | Optional. Reads your games straight from the running Steam client and unlocks more filters. The app restarts Steam once with remote debugging for this; close all games first. |

### Tools

In the *Tools* window:

- **Export / Import:** back up all artwork to a zip file or restore it from one.
- **Batch Apply:** set SteamGridDB artwork for many games at once.
- **Manage Manual Games:** add Steam games the app does not find on its own. They are loaded on every start.
- **Clean Grids:** remove images that no longer belong to any game. This happens when Steam changes the ID of a non-Steam shortcut.
- **Update Game Tiles:** refresh the icons of Start menu and desktop shortcuts.

## Building

Requirements: [Rust and the Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), [Node.js](https://nodejs.org/) and [Bun](https://bun.sh/).

```
bun i
bun tauri dev
```

`bun tauri dev` starts the app for testing; Cargo fetches the Rust dependencies on its own. An installer is built with

```
bun tauri build
```

into `src-tauri/target/release/bundle/` (`msi` on Windows, `deb` and `AppImage` on Linux).

> [!NOTE]
> The built-in update check (`src-tauri/tauri.conf.json`, `plugins.updater`) still points to the releases of the original.

## Origin

This repo is based on [Steam Art Manager](https://github.com/Tormak9970/Steam-Art-Manager) 3.32.0 by Travis Lane (Tormak). It is a separate continuation and not the official project. The changelog up to 3.31.0 comes from the original.

The original credits these for help and reference: [doZenn](https://github.com/doZenn) (advice on SteamGridDB), [Steam ROM Manager](https://github.com/SteamGridDB/steam-rom-manager), [SteamGridDB Decky Plugin](https://github.com/SteamGridDB/decky-steamgriddb), [SGDBoop](https://github.com/SteamGridDB/SGDBoop) and [node-binary-vdf](https://github.com/cbartondock/node-binary-vdf).

## License

- Like the original, the app is licensed under the [GNU GPL 3.0](LICENSE).
- The VDF parser in `crates/new-vdf-parser` is licensed under the [GNU LGPL 2.1](crates/new-vdf-parser/LICENSE).
- The app icon is based on the Font Awesome bucket icon ([Font Awesome License](https://fontawesome.com/license)).

Copyright Travis Lane (Tormak)
