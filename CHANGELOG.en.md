<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> [Deutsch](CHANGELOG.md) · <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> **English**

# Changelog

## 3.35.0

- **Custom Steam icons in backups:** Export and import now include custom icons of Steam games. Older zip files can still be imported.
- **Steam account stays selected:** The account chosen in the settings is also used after a restart.

## 3.34.1

- **Cleaning without losses:** Artwork of soundtracks, installed games and unchecked games is kept. If the list of games might be incomplete, the app asks first.
- **Safe import:** A damaged zip no longer changes anything, and you learn how many images were skipped.
- **API keys stay:** Opening and saving the settings while they were still loading could lose your keys. This is fixed.

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Steam-Art-Manager@main/docs/badges/fix-en-28.svg" alt="28 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | Artwork of soundtracks and installed games is kept when cleaning |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | If the list of games might lack titles, for example those of your Steam family, the app asks before deleting |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | Unchecked games stay unchecked when you change a filter or the preset |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | Files that aren't images are left alone in the artwork folder |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | For duplicate images you always see their current content, and “Keep Both” is locked while deleting |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | A damaged zip or empty images in it no longer replace existing artwork |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | Skipped images are reported after an import, new non-Steam games are recognized without a restart |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | Imported WebP images are named so that Steam shows them |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | The app asks about unsaved changes before exporting |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | The main window is locked while you choose the file for an import or export |
| <picture><img src="https://img.shields.io/badge/Saving-EF4444?style=flat-square" alt="Saving"></picture> | A second image of the same type no longer stays behind and reappears after a restart |
| <picture><img src="https://img.shields.io/badge/Saving-EF4444?style=flat-square" alt="Saving"></picture> | Steam now shows custom images with the uppercase extension `.WEBP` |
| <picture><img src="https://img.shields.io/badge/Saving-EF4444?style=flat-square" alt="Saving"></picture> | If a part of saving fails, the automatic logo position is no longer missing on the next attempt |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | The settings only open once they are loaded; before, this could lose your API keys |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | If the settings can't be saved, the app tries several times and tells you otherwise |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | A path to a file such as `steam.exe` no longer closes the app |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | A new Steam path only applies after a restart if you decline to reload |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | Language and automatic logo position are no longer lost if a restart is due at the same time |
| <picture><img src="https://img.shields.io/badge/Games-3B82F6?style=flat-square" alt="Games"></picture> | Switching users while loading no longer mixes the data of two users |
| <picture><img src="https://img.shields.io/badge/Games-3B82F6?style=flat-square" alt="Games"></picture> | Games added by hand are no longer lost when switching users |
| <picture><img src="https://img.shields.io/badge/Games-3B82F6?style=flat-square" alt="Games"></picture> | “Go Online” loads the full list of games |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | While the games are loading the app tells you so instead of losing the images you choose |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | A changed image is shown right after saving |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | Downloaded images are deleted on startup instead of piling up; remembered images are actually reused |
| <picture><img src="https://img.shields.io/badge/Tools-F59E0B?style=flat-square" alt="Tools"></picture> | Cancelling during the last image of “Batch Apply” now works |
| <picture><img src="https://img.shields.io/badge/Startup-E5A00D?style=flat-square" alt="Startup"></picture> | A damaged `libraryfolders.vdf` of Steam no longer closes the app |
| <picture><img src="https://img.shields.io/badge/Display-EC4899?style=flat-square" alt="Display"></picture> | Platform selection, file types and “None” are now translated, the date in the update window follows the language |
| <picture><img src="https://img.shields.io/badge/Dialogs-D946EF?style=flat-square" alt="Dialogs"></picture> | Clicking the close button several times only asks once |

</details>

## 3.34.0

- **German interface:** The app is now available in German and English. It follows the language of your system, you can change it under “Language” in the settings, without a restart.
- **Update window in German:** The changes of a new version are shown in the language of the app.

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Steam-Art-Manager@main/docs/badges/fix-en-1.svg" alt="1 bug fix – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Dialogs-D946EF?style=flat-square" alt="Dialogs"></picture> | In the game lists of “Batch Apply”, “Update Start Menu Tiles” and “Manage Manual Games” the headings are above their columns again |

</details>

## 3.33.0

- **Update function:** On startup the app looks for a new version, shows what has changed and installs it after you agree. Only signed files are accepted.
- **Safe saving:** Saving, cleaning, importing and exporting no longer lose artwork or non-Steam games. If you use 3.32.0 you should therefore update, once by hand.

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Steam-Art-Manager@main/docs/badges/fix-en-32.svg" alt="32 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Saving-EF4444?style=flat-square" alt="Saving"></picture> | Saving, cleaning, importing and exporting no longer lose artwork or non-Steam games; `shortcuts.vdf` is backed up first |
| <picture><img src="https://img.shields.io/badge/Saving-EF4444?style=flat-square" alt="Saving"></picture> | The original icon of a Steam game is backed up and can be restored |
| <picture><img src="https://img.shields.io/badge/Saving-EF4444?style=flat-square" alt="Saving"></picture> | If a single image fails, the others stay saved; changes made while saving aren't lost |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | The “Current Grids” window no longer triggers an endless loop and shows changes right away |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | Error pages and aborted downloads are no longer saved as images |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | Changed icons can be reset even after a restart |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | Locked old files, imports and icons set in Steam no longer lead to wrong artwork |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | Selected files survive errors, Clear Art also removes loose icons, the game list survives loading errors |
| <picture><img src="https://img.shields.io/badge/Artwork-8B5CF6?style=flat-square" alt="Artwork"></picture> | Current Grids no longer shows a broken image after Clear Art |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | A zip can no longer write files outside the artwork folder, a broken export is reported |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | A good backup is never replaced by an empty one, skipped images are reported |
| <picture><img src="https://img.shields.io/badge/Backup-10B981?style=flat-square" alt="Backup"></picture> | Imported artwork replaces old files with another extension |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | Conflict numbering when cleaning up starts at 1 instead of 2 |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | "Clean" no longer deletes artwork of other Steam accounts and asks if the list of games is incomplete |
| <picture><img src="https://img.shields.io/badge/Cleaning-14B8A6?style=flat-square" alt="Cleaning"></picture> | The window for duplicate images shows both side by side in a fitting size |
| <picture><img src="https://img.shields.io/badge/Games-3B82F6?style=flat-square" alt="Games"></picture> | Loading no longer gets stuck on errors, switching the Steam account reloads everything |
| <picture><img src="https://img.shields.io/badge/Games-3B82F6?style=flat-square" alt="Games"></picture> | Manual games: Added only appears if the game was really added, and the custom art mark is correct |
| <picture><img src="https://img.shields.io/badge/Search-0EA5E9?style=flat-square" alt="Search"></picture> | SteamGridDB finds the right game by its Steam ID |
| <picture><img src="https://img.shields.io/badge/Search-0EA5E9?style=flat-square" alt="Search"></picture> | The search text is cleared when the filter changes, Ctrl+F no longer fails with dropdowns |
| <picture><img src="https://img.shields.io/badge/Display-EC4899?style=flat-square" alt="Display"></picture> | The page info below the images no longer counts one too many and shows 0 when nothing was found |
| <picture><img src="https://img.shields.io/badge/Display-EC4899?style=flat-square" alt="Display"></picture> | Lists no longer stay empty after searching or resizing, no artwork of the previous game, "Missing Grids Only" no longer crashes |
| <picture><img src="https://img.shields.io/badge/Display-EC4899?style=flat-square" alt="Display"></picture> | Game names with angle brackets are shown completely in tooltips |
| <picture><img src="https://img.shields.io/badge/Dialogs-D946EF?style=flat-square" alt="Dialogs"></picture> | Questions appear one after another and can no longer be dismissed with Esc |
| <picture><img src="https://img.shields.io/badge/Dialogs-D946EF?style=flat-square" alt="Dialogs"></picture> | Manual games can be saved, original artwork is applied to the right type, batch jobs can be cancelled |
| <picture><img src="https://img.shields.io/badge/Tools-F59E0B?style=flat-square" alt="Tools"></picture> | Start menu icons: big images are scaled down, the old icon is kept on errors |
| <picture><img src="https://img.shields.io/badge/Tools-F59E0B?style=flat-square" alt="Tools"></picture> | Batch Apply only starts with internet and API key, Missing also finds games after Clear Art |
| <picture><img src="https://img.shields.io/badge/Startup-E5A00D?style=flat-square" alt="Startup"></picture> | Starting without an internet connection no longer freezes the app, it asks whether to continue offline |
| <picture><img src="https://img.shields.io/badge/Startup-E5A00D?style=flat-square" alt="Startup"></picture> | Unusual profile names, accounts without games and other programs on port 8080 no longer close the app |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | Custom names, remembered images and the list view survive a restart |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | A damaged settings file no longer prevents the start, API keys are no longer logged |
| <picture><img src="https://img.shields.io/badge/Settings-64748B?style=flat-square" alt="Settings"></picture> | A locked file no longer resets the settings, API keys are saved for the selected account, the log folder opens |
| <picture><img src="https://img.shields.io/badge/Security-2EA44F?style=flat-square" alt="Security"></picture> | Notes of other users are only shown as text |

</details>

## 3.32.0

- First own version of this repo, based on Steam Art Manager 3.32.0
- Removed the update check of the original, the app no longer downloads updates from there

Older versions: [changelog of the original](CHANGELOG-ORIGINAL.md)
