<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <a href="README.md">Deutsch</a> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <b>English</b>

<img src="src-tauri/icons/icon.png" width="112" alt="Steam Art Manager">

# Steam Art Manager

**Your own artwork for your Steam library: covers, banners, backgrounds, logos and icons.**

For Windows and Linux · artwork from SteamGridDB or your own files

![Version](https://img.shields.io/github/v/release/Hiarni/Steam-Art-Manager?label=Version&color=5b6cff)
![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-dea584?logo=rust&logoColor=white)
![License](https://img.shields.io/badge/License-GPL--3.0-f5a623)

[**Download**](../../releases/latest) · [**All versions**](../../releases) · [**Changelog**](CHANGELOG.en.md)

</div>

![Main window with games on the left and SteamGridDB artwork on the right](docs/hauptfenster.png)

*All pictures show made-up games.*

## Installation

The files are attached to the [latest release](../../releases/latest):

| System | File |
|:--|:--|
| Windows | Run `Steam.Art.Manager_…_x64_en-US.msi`. It is about 290 MB because WebView2 is included for installing without internet. |
| Linux (Debian, Ubuntu) | `Steam.Art.Manager_…_amd64.deb` |
| Linux (others) | Make `Steam.Art.Manager_…_amd64.AppImage` executable and start it |

On startup the app asks GitHub whether there is a new version and shows what has changed, in the language of the app. After you agree, it downloads and installs the version; unsigned or altered files are rejected. The `.deb` package only gets a link to the download page. *Skip* closes the message until the next start. Version 3.32.0 does not have this check yet, update from there once by hand.

![Window with a new version and its changes](docs/update.png)

## What it does

- Set artwork for Steam games and non-Steam shortcuts: Capsule, Wide Capsule, Hero, Logo and Icon
- Browse and apply matching artwork from [SteamGridDB](https://www.steamgriddb.com) or use your own files, animated ones too
- Preview artwork in large first, hero images with the area Steam actually shows
- Set the position and size of the logo on the hero image
- View the original Steam artwork and put it back
- Show games as tiles or as a list, search, filter, sort and hide them
- Set artwork for many games at once
- Back up all artwork to a zip and restore it
- Clean out orphaned images
- Refresh the icons of Steam entries in the Start menu
- Dark or light theme, or matching your system
- Interface in German or English, switchable without a restart

## Usage

1. Start the app and enter your SteamGridDB key in the settings (see [Settings](#settings)).
2. Pick a game under *Games*; switch between *Steam* and *Non Steam* at the top.
3. Under *Grids*, choose the art type with *Type* and click an image. Nothing is applied until you save, so you can edit many games at once.
4. Click *Save* at the bottom. *Cancel* discards all changes. Before the app changes non-Steam shortcuts, it keeps a copy of their file as `shortcuts.vdf.bak`.

Without internet the app can start offline if you want. *Go Online* at the bottom reconnects to SteamGridDB.

### Finding games

![List of games sorted by playtime with the filter menu open](docs/filter.png)

- **View:** as tiles or as a list, with small, medium or large images (*Grid Size*).
- **Search:** by name or app ID. `Ctrl+F` jumps to the search field.
- **Sort:** alphabetically, by last played or by playtime.
- **Restrict** (*Restrict Games*): installed games only, only games without an image of the chosen type, include hidden games.
- **Hide:** with the eye on a game. This only applies in this app, not in Steam.

*Use Steam Client* adds:

- **Filters:** collections, store categories, store tags, review score, Family Sharing and the compatibility rating for Steam Deck, Steam Frame, Steam Machine and SteamOS.
- **Sorting:** purchase date, release date and review score.

### Choosing artwork

![Preview of a hero image with the area Steam shows](docs/vorschau.png)

- **SteamGridDB filters:** under *Options* on the left you choose style, dimensions, file format, static or animated, and content such as *Adult Content* for each art type.
- **Preview** (*View Grid*): shows the image in large with author, style, dimensions and notes. For hero images, *Show Steam Cropping* marks the part that is always visible in Steam.
- **Wrong game found:** pick another match under *Browsing* or search yourself with *Customize Search*.

More functions are in the *Grid Options* menu above the images:

- **Upload Local Art:** use a file of your own (JPG, PNG, WebP, ICO, GIF or WebM).
- **View Original Grids:** view the original Steam artwork (all except the icon) and put single images back.
- **Set Logo Position:** set width, height and place of the logo on the hero image.
- **Show Selected Grids:** only show images you have picked for this game before. *Cache Selected Grids* must be on for this.

![Setting the logo position on the hero image](docs/position.png)

Every game has its own buttons: *Grids* shows all five images it has right now, *Clear Art* removes all your own images of that game and *Discard Changes* discards only the changes to that game.

![All current images of a game](docs/bilder.png)

### Tools

![Tools window with six tools](docs/werkzeuge.png)

The buttons only show symbols, the name appears when you hover over them. In this order:

- **Export / Import:** back up all artwork to a zip file or restore it from one. After an import you learn whether images were skipped. Custom icons of Steam games are included, and older zip files can still be imported.
- **Batch Apply:** set the first matching SteamGridDB image for all selected games, for the chosen art type or for all five with *All Grid Types*. Needs an internet connection and the SteamGridDB key.
- **Manage Manual Games:** add Steam games the app does not find on its own, by search or by hand. They are loaded on every start.
- **Clean Grids:** remove images that no longer belong to any game, for example from demos or deleted shortcuts. With *Custom* you choose the games yourself. The app asks before deleting if your list of games might be incomplete.
- **Update Game Tiles:** match the icons of existing Steam entries in the Start menu to the icons you changed.

![Batch Apply with a selection of games](docs/stapel.png)

If *Clean Grids* finds two images for the same game and art type, it shows both and asks which one to keep.

![Two images for the same game, one of them is kept](docs/aufraeumen.png)

### Settings

![Settings window](docs/einstellungen.png)

| Setting | What it is for |
|:--|:--|
| **Steam Install Path** | Folder of your Steam installation. Restart the app after changing it. |
| **SteamGrid Api Key** | Needed to see artwork from SteamGridDB. Free: sign in to [SteamGridDB](https://www.steamgriddb.com) with Steam, create a key under *Preferences → API* and paste it here. |
| **Steam Api key** | Optional, recommended for large libraries. Loads your games faster through the Steam Web API and includes games marked as private. Get a key on the [Steam key page](https://steamcommunity.com/dev/apikey). |
| **Use Steam Client** | Optional and experimental. Reads your games straight from the running Steam client and unlocks more filters and sorting. The app restarts Steam once with remote debugging for this; close all games first. |
| **App Types to Display** | Which kinds of Steam entries appear: games, demos, applications and betas. |
| **Cache Selected Grids** | Remembers chosen images for *Show Selected Grids*. *Clear Cache* empties it. |
| **Preview Grids by Default** | Clicking an image opens the preview instead of applying it right away. |
| **Language** | German or English. *System* uses the language of your system. Applies right after saving. |
| **Steam User** | Which Steam account on this PC the artwork is for. The choice is kept after a restart. |
| **Automatically Generate Logo Config** | Helps when Steam does not show custom logos. |
| **Debug Mode** | Opens the developer tools for troubleshooting. |

![Settings with the choice of language](docs/sprache.png)

The folder button at the bottom opens the logs. Keys and settings stay on your PC, on Windows in `%APPDATA%\dev.tormak.steam-art-manager\settings.json`, on Linux in `~/.config/dev.tormak.steam-art-manager/settings.json`.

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

## Origin

This repo is based on [Steam Art Manager](https://github.com/Tormak9970/Steam-Art-Manager) 3.32.0 by Travis Lane (Tormak). It is a separate continuation and not the official project. It has been changed since December 2026; updates come only from this repo, not from the original. Its changelog up to 3.31.0 is in [CHANGELOG-ORIGINAL.md](CHANGELOG-ORIGINAL.md).

Steam is a trademark of Valve Corporation. This project is not affiliated with Valve, Steam or SteamGridDB.

The original credits these for help and reference: [doZenn](https://github.com/doZenn) (advice on SteamGridDB), [Steam ROM Manager](https://github.com/SteamGridDB/steam-rom-manager), [SteamGridDB Decky Plugin](https://github.com/SteamGridDB/decky-steamgriddb), [SGDBoop](https://github.com/SteamGridDB/SGDBoop) and [node-binary-vdf](https://github.com/cbartondock/node-binary-vdf).

## License

- Like the original, the app is licensed under the [GNU GPL 3.0](LICENSE).
- The VDF parser in `crates/new-vdf-parser` is licensed under the [GNU LGPL 2.1](crates/new-vdf-parser/LICENSE).
- The app icon is based on the Font Awesome bucket icon ([Font Awesome License](https://fontawesome.com/license)).

Copyright Travis Lane (Tormak), changes since December 2026 by Hiarni
