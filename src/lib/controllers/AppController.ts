import { t } from "@i18n";
/**
 * Steam Art Manager is a tool for setting the artwork of your Steam library.
 * Copyright (C) 2024 Travis Lane (Tormak)
 * 
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>
 */
import { Platforms, activeUserId, appLibraryCache, autoGenLogoPos, cacheSelectedGrids, canSave, currentPlatform, customGameNames, gridType, isOnline, loadingGames, manualSteamGames, needsSGDBAPIKey, needsSteamKey, nonSteamGames, originalAppLibraryCache, originalLogoPositions, originalSteamShortcuts, savedManualGames, selectedGameAppId, selectedGameName, showErrorSnackbar, showInfoSnackbar, steamGames, steamKey, steamLogoPositions, steamShortcuts, steamUsers, unfilteredLibraryCache, useCEFInjection } from "@stores/AppState";
import { cleanConflicts, gameSearchModalCancel, gameSearchModalDefault, gameSearchModalSelect, gridModalInfo, showCleanConflictDialog, showGameSearchModal, showGridModal, showSettingsModal } from "@stores/Modals";
import { GridTypes, type ChangedPath, type LibraryCacheEntry, type LogoPinPositions, type SGDBGame, type SGDBImage, type SteamLogoConfig, type SteamShortcut } from "@types";
import * as fs from "@tauri-apps/plugin-fs";
import { markImagesChanged, restartApp } from "@utils";
import { createTippy } from "svelte-tippy";
import { get } from "svelte/store";
import { hideAll, type Instance, type Props } from "tippy.js";
import "tippy.js/dist/tippy.css";
import { CacheController } from "./CacheController";
import { SteamController } from "./SteamController";
import { DialogController } from "./utils/DialogController";
import { LogController } from "./utils/LogController";
import { RustInterop } from "./utils/RustInterop";
import { SettingsController } from "./utils/SettingsController";

/**
 * The main controller for the application.
 */
export class AppController {
  private static tippyInstance: Instance<Props>;

  static tippy = createTippy({
    hideOnClick: false,
    duration: 100,
    theme: "sarm",
    arrow: true,
    appendTo: "parent"
  });

  static onTippyShow(instance: Instance<Props>): void {
    if (AppController.tippyInstance) {
      hideAll();
    }

    AppController.tippyInstance = instance;
  }

  /**
   * Sets up the AppController.
   * ? Logging complete.
   */
  static async setup(): Promise<void> {
    CacheController.init();

    await SettingsController.init();

    LogController.log("App setup complete.");
  }

  /**
   * Sets up the AppController.
   * ? Logging complete.
   */
  static async init(): Promise<void> {
    const appIsOnline = get(isOnline);
    LogController.log(`App loaded. IsOnline: ${appIsOnline}.`);

    AppController.loadGames().then(() => {
      if (get(needsSGDBAPIKey)) {
        showSettingsModal.set(true);
      }
    });
  }

  private static latestLoad = 0;
  private static isSaving = false;

  /**
   * Loads the active user's games.
   */
  private static async loadGames(): Promise<void> {
    const currentLoad = ++AppController.latestLoad;
    loadingGames.set(true);
    markImagesChanged();

    try {
      await SteamController.getUserApps();
    } catch (e: any) {
      get(showErrorSnackbar)({ message: t("Failed to load games") });
      LogController.error(`Failed to load games. Error: ${e?.message ?? e}`);
    } finally {
      if (currentLoad === AppController.latestLoad) {
        loadingGames.set(false);
        canSave.set(AppController.hasUnsavedChanges());
      }
    }
  }

  /**
   * Saves the current changes
   * @returns Whether the changes were saved.
   * ? Logging complete.
   */
  static async saveChanges(): Promise<boolean> {
    if (AppController.isSaving) {
      LogController.warn("Skipped saving, because the previous one is not finished.");
      return false;
    }

    AppController.isSaving = true;
    try {
      return await AppController.writeChanges();
    } catch (e: any) {
      get(showErrorSnackbar)({ message: t("Changes failed.") });
      LogController.error(`Changes failed. ${e?.message ?? e}`);
      return false;
    } finally {
      AppController.isSaving = false;
    }
  }

  /**
   * Checks if there are images, icons or logo positions that differ from the saved ones.
   */
  private static hasUnsavedChanges(): boolean {
    const current = get(appLibraryCache);
    const saved = get(originalAppLibraryCache);
    const appIds = new Set([ ...Object.keys(current), ...Object.keys(saved) ]);

    for (const appId of appIds) {
      for (const type of Object.values(GridTypes)) {
        if ((current[appId]?.[type] ?? "") !== (saved[appId]?.[type] ?? "")) return true;
      }
    }

    const getIcons = (shortcuts: SteamShortcut[]) => JSON.stringify(shortcuts.map((shortcut) => [ shortcut.appid, shortcut.icon ?? "" ]));

    return getIcons(get(steamShortcuts)) !== getIcons(get(originalSteamShortcuts)) || JSON.stringify(get(steamLogoPositions)) !== JSON.stringify(get(originalLogoPositions));
  }

  /**
   * Updates the stores with the images that were saved. Changes made in the meantime are kept.
   * @param changedPaths The saved images.
   * @param writtenCache The images at the time of saving.
   * @param writtenShortcuts The shortcuts at the time of saving.
   * @param succeeded Whether everything was saved.
   */
  private static applySavedImages(changedPaths: ChangedPath[], writtenCache: Record<string, LibraryCacheEntry>, writtenShortcuts: SteamShortcut[], succeeded: boolean): void {
    const unfilteredCache = get(unfilteredLibraryCache);
    const currentCache = get(appLibraryCache);
    const currentShortcuts = get(steamShortcuts);
    markImagesChanged(changedPaths.flatMap(({ targetPath, oldPath }) => [ targetPath, oldPath ]));
    const savedCache = succeeded ? structuredClone(writtenCache) : structuredClone(get(originalAppLibraryCache));

    for (const { appId, gridType: type, oldPath, targetPath, originalPath } of changedPaths) {
      const isRemoved = targetPath === "REMOVE";
      const writtenShortcut = writtenShortcuts.find((shortcut) => shortcut.appid.toString() === appId);
      const writtenPath = writtenCache[appId]?.[type];
      let newPath = isRemoved ? unfilteredCache[appId]?.[type] ?? "" : targetPath;

      if (type === GridTypes.ICON && !writtenShortcut) {
        // ? Icons of Steam games are replaced in place, the original one is kept next to it.
        newPath = oldPath;
        if (oldPath) unfilteredCache[appId] = { ...unfilteredCache[appId], [type]: originalPath };
      }

      savedCache[appId] = { ...savedCache[appId], [type]: newPath };
      if (currentCache[appId]?.[type] === writtenPath) currentCache[appId] = { ...currentCache[appId], [type]: newPath };

      if (type === GridTypes.ICON && writtenShortcut) {
        const currentShortcut = currentShortcuts.find((shortcut) => shortcut.appid.toString() === appId);
        const newIcon = isRemoved ? "" : targetPath;

        if (currentShortcut && currentShortcut.icon === writtenShortcut.icon) currentShortcut.icon = newIcon;
        writtenShortcut.icon = newIcon;
      }
    }

    unfilteredLibraryCache.set(unfilteredCache);
    originalAppLibraryCache.set(savedCache);
    if (succeeded) originalSteamShortcuts.set(structuredClone(writtenShortcuts));
    appLibraryCache.set(currentCache);
    steamShortcuts.set(currentShortcuts);
  }

  /**
   * Writes the current changes to the disk. The user can continue to edit in the meantime.
   * @returns Whether all changes were saved.
   */
  private static async writeChanges(): Promise<boolean> {
    LogController.log("Saving changes...");

    const userId = get(activeUserId);
    const originalCache = get(originalAppLibraryCache);
    const libraryCache = structuredClone(get(appLibraryCache));
    const shortcuts = structuredClone(get(steamShortcuts));

    const shortcutEntries = shortcuts.map((shortcut) => [ shortcut.appid, shortcut.icon ]);
    const shortcutIcons = Object.fromEntries(shortcutEntries);

    const originalIconEntries = get(originalSteamShortcuts).map((shortcut) => [ shortcut.appid, shortcut.icon ]);
    const originalShortcutIcons = Object.fromEntries(originalIconEntries);

    const originalLogoPos = get(originalLogoPositions);
    const writtenLogoPos = JSON.stringify(get(steamLogoPositions));
    let steamLogoPos = structuredClone(get(steamLogoPositions));
    const logoPosStrings: Record<string, string> = {};
    const autoGenPositions: Record<string, SteamLogoConfig> = {};

    if (get(autoGenLogoPos)) {
      const newLogoPositions = {...steamLogoPos}

      for (const [appid, cache] of Object.entries(libraryCache)) {
        const hasNewLogo = cache.Logo !== originalCache[appid]?.Logo && cache.Logo !== "REMOVE";

        if (hasNewLogo) {
          autoGenPositions[appid] = {
            nVersion: 1,
            logoPosition: {
              pinnedPosition: "BottomLeft",
              nHeightPct: 50,
              nWidthPct: 50
            }
          }
        }
      }

      steamLogoPos = {
        ...autoGenPositions,
        ...newLogoPositions,
      }
    }

    for (const [ appid, steamLogo ] of Object.entries(steamLogoPos)) {
      const originalPos = originalLogoPos[appid]?.logoPosition;
      const logoPos = steamLogo?.logoPosition;

      if (!logoPos) continue;
      if (logoPos.nHeightPct !== originalPos?.nHeightPct || logoPos.nWidthPct !== originalPos?.nWidthPct || logoPos.pinnedPosition !== originalPos?.pinnedPosition) {
        logoPosStrings[appid] = logoPos.pinnedPosition === "REMOVE" ? "REMOVE" : JSON.stringify(steamLogo);
      }
    }

    const result = await RustInterop.saveChanges(userId.toString(), libraryCache, originalCache, shortcutIcons, originalShortcutIcons, logoPosStrings);
    const succeeded = Array.isArray(result);
    const changedPaths = succeeded ? result : result.applied ?? [];

    // ? The user was switched while saving, the stores belong to someone else now.
    if (get(activeUserId) !== userId) return succeeded;

    AppController.applySavedImages(changedPaths, libraryCache, shortcuts, succeeded);

    if (!succeeded) {
      get(showErrorSnackbar)({ message: t("Changes failed.") });
      LogController.error(`Changes failed. ${result.error}`);

      // ? The saved logos aren't new for the next attempt, their positions would be missing.
      const missingPositions = changedPaths.filter(({ appId, gridType: type }) => type === GridTypes.LOGO && autoGenPositions[appId]);
      if (missingPositions.length > 0) {
        steamLogoPositions.set({ ...Object.fromEntries(missingPositions.map(({ appId }) => [ appId, autoGenPositions[appId] ])), ...get(steamLogoPositions) });
      }

      // ? Some icons might have been written nevertheless.
      originalSteamShortcuts.set(Object.values(await RustInterop.readShortcutsVdf(userId.toString())));
      return false;
    }

    const logoPosEntries = Object.entries(steamLogoPos).filter(([ _, logoPos ]) => {
      return logoPos?.logoPosition && logoPos.logoPosition.pinnedPosition !== "REMOVE";
    });
    const logoPos = Object.fromEntries(logoPosEntries);
    originalLogoPositions.set(structuredClone(logoPos));
    if (JSON.stringify(get(steamLogoPositions)) === writtenLogoPos) steamLogoPositions.set(structuredClone(logoPos));

    const skippedIcons = changedPaths.filter((path) => path.targetPath === "REMOVE" && path.sourcePath !== "REMOVE");

    if (skippedIcons.length > 0) {
      get(showErrorSnackbar)({ message: t("Saved, but {0} icon(s) can't be set", skippedIcons.length) });
      LogController.warn(`Steam has no icon to replace for: ${skippedIcons.map((path) => path.appId).join(", ")}.`);
    } else {
      get(showInfoSnackbar)({ message: t("Changes saved") });
    }
    LogController.log("Saved changes.");

    canSave.set(AppController.hasUnsavedChanges());
    return true;
  }

  /**
   * Discards the current changes.
   * ? Logging complete.
   */
  static discardChanges(): void {
    if (AppController.isSaving) {
      get(showErrorSnackbar)({ message: t("Your changes are being saved") });
      return;
    }

    const originalCache = get(originalAppLibraryCache);
    appLibraryCache.set(structuredClone(originalCache));

    const originalShortcuts = get(originalSteamShortcuts);
    steamShortcuts.set(structuredClone(originalShortcuts));

    const originalLogoCache = get(originalLogoPositions);
    steamLogoPositions.set(structuredClone(originalLogoCache));

    get(showInfoSnackbar)({ message: t("Changes discarded") });
    LogController.log("Discarded changes.");
    
    canSave.set(false);
  }

  /**
   * Clears the cached grids.
   * ! Logging incomplete.
   */
  static async clearCachedGrids(): Promise<void> {
    const choice = await DialogController.ask("This Action can't be Undone!", "WARNING", t("Clearing your cache will permanently delete these images. Are you sure?"), t("Yes"), t("No"));

    if (choice) {
      await CacheController.invalidateSelectedCache();
      get(showInfoSnackbar)({ message: t("Selected cache cleared") });
    }
  }

  /**
   * Discard changes for a given app.
   * @param appId The id of the app to clear changes for.
   */
  static discardChangesForGame(appId: string): void {
    if (AppController.isSaving) {
      get(showErrorSnackbar)({ message: t("Your changes are being saved") });
      return;
    }

    const originalCache = get(originalAppLibraryCache);
    const originalLogoCache = get(originalLogoPositions);
    const originalShortcuts = get(originalSteamShortcuts);

    const appCache = get(appLibraryCache);
    const shortcuts = get(steamShortcuts);
    const logoPositionCache = get(steamLogoPositions);
    const platform = get(currentPlatform);

    if (platform === Platforms.NON_STEAM) {
      const shortcutToEdit = shortcuts.find((shortcut) => shortcut.appid.toString() === appId);
      const originalShortcut = originalShortcuts.find((shortcut) => shortcut.appid.toString() === appId);
      if (shortcutToEdit && originalShortcut) shortcutToEdit.icon = originalShortcut.icon;
      steamShortcuts.set(structuredClone(shortcuts));
    }
    
    if (originalCache[appId]) {
      appCache[appId] = originalCache[appId];
    } else {
      delete appCache[appId];
    }
    appLibraryCache.set(structuredClone(appCache));

    if (originalLogoCache[appId]) {
      logoPositionCache[appId] = originalLogoCache[appId];
    } else {
      delete logoPositionCache[appId];
    }
    steamLogoPositions.set(structuredClone(logoPositionCache));

    get(showInfoSnackbar)({ message: t("Changes discarded") });
    LogController.log(`Discarded changes for ${appId}.`);
    
    canSave.set(AppController.hasUnsavedChanges());
  }

  /**
   * Clears all custom grids for a given app.
   * @param appId The id of the app to clear art for.
   */
  static clearCustomArtForGame(appId: string): void {
    if (AppController.isLoadingGames()) return;

    const appCache = get(appLibraryCache);
    const shortcuts = get(steamShortcuts);
    const shortcut = shortcuts.find((shortcut) => shortcut.appid.toString() === appId);
    const originalShortcut = get(originalSteamShortcuts).find((shortcut) => shortcut.appid.toString() === appId);
    // ? An icon that was set in Steam itself is none of the app's business.
    const keepsIcon = !!shortcut && !!originalShortcut?.icon && !AppController.isOwnIcon(appId, originalShortcut.icon);

    if (shortcut) {
      shortcut.icon = keepsIcon ? originalShortcut.icon : "";
      steamShortcuts.set(structuredClone(shortcuts));
    }

    appCache[appId] = {
      "Capsule": "REMOVE",
      "Wide Capsule": "REMOVE",
      "Hero": "REMOVE",
      "Logo": "REMOVE",
      "Icon": keepsIcon ? get(originalAppLibraryCache)[appId]?.Icon : "REMOVE"
    };
    appLibraryCache.set(structuredClone(appCache));

    get(showInfoSnackbar)({ message: t("Cleared grids") });
    LogController.log(`Cleared grids for ${appId}.`);
    
    canSave.set(true);
  }

  /**
   * Clears the custom name for a given app.
   * @param appId The id of the app to clear the name of.
   */
  static clearCustomNameForGame(appId: string): void {
    const customNames = get(customGameNames);
    delete customNames[appId];
    customGameNames.set(customNames);
    LogController.log(`Cleared custom name for ${appId}`);
  }

  /**
   * Opens a SteamGridDB image for viewing.
   * @param grid The grid info of the grid to view.
   */
  static viewSteamGridImage(grid: SGDBImage): void {
    showGridModal.set(true);
    gridModalInfo.set(grid);
  }

  /**
   * Sets the provided art for the current game and grid type.
   * @param path The path of the new art.
   * @param selectedGridType The type to set. Defaults to the selected one.
   * @param selectedGameId The game to set it for. Defaults to the selected one.
   * @returns Whether the art was set.
   * ? Logging complete.
   */
  static setCustomArt(path: string, selectedGridType = get(gridType), selectedGameId = get(selectedGameAppId)): boolean {
    if (AppController.isLoadingGames()) return false;

    const gameName = get(selectedGameName);
    const gameImages = get(appLibraryCache);

    if (!gameImages[selectedGameId]) {
      // @ts-ignore
      gameImages[selectedGameId] = {};
    }
    
    gameImages[selectedGameId][selectedGridType] = path;

    if (selectedGridType === GridTypes.ICON) {
      const shortcuts = get(steamShortcuts);
      const shortcut = shortcuts.find((s) => s.appid.toString() === selectedGameId);
      if (shortcut) shortcut.icon = path;
      steamShortcuts.set(shortcuts);
    }

    appLibraryCache.set(gameImages);
    canSave.set(true);

    LogController.log(`Set ${selectedGridType} for ${gameName} (${selectedGameId}) to ${path}.`);
    return true;
  }

  /**
   * Sets the image for a game to the provided image.
   * @param image The grid to set.
   * ? Logging complete.
   */
  static async setSteamGridArt(image: SGDBImage): Promise<void> {
    if (AppController.isLoadingGames()) return;

    const id = image.id.toString();
    const url = image.url;

    let imgUrl = url.toString();
    if (imgUrl.endsWith("?")) imgUrl = imgUrl.substring(0, imgUrl.length - 1);
    
    const selectedGameId = get(selectedGameAppId);
    const gameName = get(selectedGameName);
    const selectedGridType = get(gridType);

    const userId = get(activeUserId);

    await CacheController.restoreSelectedGrid(selectedGameId, selectedGridType, imgUrl);
    const localPath = await CacheController.getGridImage(id, imgUrl, true, selectedGridType);

    // ? The user could have been switched or the games reloaded during the download.
    if (get(activeUserId) !== userId || AppController.isLoadingGames()) return;

    if (localPath) {
      if (get(cacheSelectedGrids)) {
        await CacheController.cacheSelectedGrid(selectedGameId, selectedGridType, image, localPath);
      }

      const gameImages = get(appLibraryCache);

      if (!gameImages[selectedGameId]) {
        // @ts-ignore
        gameImages[selectedGameId] = {};
      }

      gameImages[selectedGameId][selectedGridType] = localPath;
      
      if (selectedGridType === GridTypes.ICON) {
        const shortcuts = get(steamShortcuts);
        const shortcut = shortcuts.find((s) => s.appid.toString() === selectedGameId);
        if (shortcut) shortcut.icon = localPath;
        steamShortcuts.set(shortcuts);
      }

      appLibraryCache.set(gameImages);
      canSave.set(true);

      LogController.log(`Set ${selectedGridType} for ${gameName} (${selectedGameId}) to ${localPath}.`);
    } else {
      LogController.log(`Failed to set ${selectedGridType} for ${gameName} (${selectedGameId}) to ${localPath}.`);
    }
  }

  /**
   * Clears the logo position for a given app.
   * @param appid The id of the app to clear the logo position of.
   */
  static clearLogoPosition(appid: string): void {
    if (AppController.isLoadingGames()) return;

    const logoPositionCache = get(steamLogoPositions);
    logoPositionCache[appid].logoPosition.pinnedPosition = "REMOVE";
    steamLogoPositions.set(structuredClone(logoPositionCache));

    LogController.log(`Cleared logo position for ${appid}`);

    canSave.set(true);
  }

  /**
   * Sets the logo position for the provided game.
   * @param appId The id of the app to save the logo position for.
   * @param pinPosition The position of the logo.
   * @param heightPct The height percentage.
   * @param widthPct The width percentage.
   * ? Logging complete.
   */
  static setLogoPosition(appId: string, pinPosition: LogoPinPositions, heightPct: number, widthPct: number): void {
    if (AppController.isLoadingGames()) return;

    const logoPositions = get(steamLogoPositions);

    const currentPos = logoPositions[appId];
    logoPositions[appId] = {
      nVersion: currentPos?.nVersion ?? 1,
      logoPosition: {
        pinnedPosition: pinPosition,
        nHeightPct: heightPct,
        nWidthPct: widthPct
      }
    }

    steamLogoPositions.set(logoPositions);
    canSave.set(true);

    LogController.log(`Updated logo position for game ${appId}`);
  }

  /**
   * Gets the names of all shortcuts that can be identified by their name.
   * @param shortcuts The user's shortcuts.
   * @returns A list of [appid, name].
   */
  private static getUniqueShortcutNames(shortcuts: SteamShortcut[]): [string, string][] {
    const entries = shortcuts.map((shortcut): [string, string] => [ shortcut.appid.toString(), SteamController.getShortcutName(shortcut) ]);
    return entries.filter(([ _, name ]) => name && entries.filter((entry) => entry[1] === name).length === 1);
  }

  /**
   * Reloads the grids from the user's grid folder. Discards unsaved changes.
   */
  static async reloadGrids(): Promise<void> {
    const apps = SteamController.loadedApps;
    markImagesChanged();
    const manualIds = get(manualSteamGames).map((game) => game.appid);
    const libraryCache = await SteamController.getCacheData(apps, get(nonSteamGames));

    // ? Games are only listed if they have images, that might have changed.
    steamGames.set(apps.filter((app) => libraryCache[app.appid] && !manualIds.includes(app.appid)));
  }

  /**
   * Checks if a shortcut's icon was set by the app.
   */
  private static isOwnIcon(appId: string, icon?: string): boolean {
    return !!icon?.split(/[\\/]/).pop()?.startsWith(`${appId}_icon.`);
  }

  /**
   * Updates all shortcuts whose icon was deleted from the user's grid folder. Expects that there are no unsaved changes.
   */
  static async updateDeletedShortcutIcons(): Promise<void> {
    const shortcuts = get(steamShortcuts);
    const libraryCache = get(appLibraryCache);
    let hasChanged = false;

    for (const shortcut of shortcuts) {
      const appId = shortcut.appid.toString();

      if (!AppController.isOwnIcon(appId, shortcut.icon)) continue;
      if (await fs.exists(shortcut.icon).catch(() => true)) continue;

      shortcut.icon = libraryCache[appId]?.Icon ?? "";
      hasChanged = true;
    }

    if (!hasChanged) return;

    steamShortcuts.set(shortcuts);
    canSave.set(true);
    await AppController.saveChanges();
  }

  /**
   * Checks if the games are being loaded, notifies the user if so. Changes would be overwritten.
   */
  static isLoadingGames(): boolean {
    if (!get(loadingGames)) return false;

    get(showErrorSnackbar)({ message: t("Your games aren't loaded yet") });
    return true;
  }

  /**
   * Checks if the games are loaded, notifies the user if not.
   */
  private static areGamesLoaded(): boolean {
    if (!get(loadingGames) && SteamController.knownSteamAppIds.length > 0) return true;

    get(showErrorSnackbar)({ message: t("Your games aren't loaded yet") });
    LogController.warn("The list of games is not loaded.");
    return false;
  }

  /**
   * Gets the icon paths of all Steam games. They are located in Steam's library cache instead of the grids folder.
   */
  private static getLibraryIcons(): Record<string, string> {
    const shortcutIds = get(steamShortcuts).map((shortcut) => shortcut.appid.toString());
    const entries = Object.entries(get(originalAppLibraryCache)).map(([ appId, grids ]) => [ appId, grids[GridTypes.ICON] ]);

    return Object.fromEntries(entries.filter(([ appId, path ]) => !!path && !shortcutIds.includes(appId!)));
  }

  /**
   * Prompts the user to select a .zip file containing steam game art.
   * ? Logging complete.
   */
  static async importGrids(): Promise<void> {
    if (AppController.isLoadingGames()) return;

    LogController.log("Prompting user to grids.");
    let succeeded: boolean;
    let iconsToSet: Record<string, string>;
    let numSkipped: number;

    try {
      // ? Shortcuts might have been added since the app was started.
      SteamController.setShortcuts(Object.values(await RustInterop.readShortcutsVdf(get(activeUserId).toString())));
      const idsMapEntries = AppController.getUniqueShortcutNames(get(steamShortcuts)).map(([ shortcutId, name ]) => [ name, shortcutId ]);
      const shortcutIdsMap = Object.fromEntries(idsMapEntries);

      [ succeeded, iconsToSet, numSkipped ] = await RustInterop.importGridsFromZip(get(activeUserId).toString(), shortcutIdsMap, AppController.getLibraryIcons());
    } catch (e: any) {
      get(showErrorSnackbar)({ message: t("Import failed.") });
      LogController.error(`Import failed. ${e}`);
      // ? Some images might have been imported nevertheless.
      await AppController.reloadGrids();
      return;
    }

    if (succeeded) {
      const shortcuts = get(steamShortcuts);
      const shortcutIds = Object.values(shortcuts).map((shortcut) => shortcut.appid.toString());
      
      for (const [ id, path ] of Object.entries(iconsToSet)) {
        if (shortcutIds.includes(id)) {
          const shortcut = shortcuts.find((s) => s.appid.toString() === id)!;
          shortcut.icon = path;
        }
      }

      steamShortcuts.set(shortcuts);

      const savedIcons = await AppController.saveChanges();
      await AppController.reloadGrids();

      if (!savedIcons) {
        // ? The images are imported, only the icons in the shortcuts.vdf are missing.
        canSave.set(true);
        return;
      }

      get(showInfoSnackbar)({ message: numSkipped === 0 ? t("Import successful") : t("Imported, skipped {0} image(s) that are broken or of unknown games", numSkipped) });
      LogController.log("Successfully imported user's grids.");
    } else {
      LogController.log("Import grids cancelled.");
    }
  }

  /**
   * Exports the user's grids directory to a .zip file and prompts them to save.
   * ? Logging complete.
   */
  static async exportGrids(): Promise<void> {
    if (AppController.isLoadingGames()) return;

    LogController.log("Prompting user to export.");
    const shortcuts = get(steamShortcuts);
    const games = get(steamGames);
    const manualGames = get(manualSteamGames);

    // ? Also contains the games that aren't shown.
    let platformEntries: [string, string][] = SteamController.knownSteamAppIds.map((appId) => [ appId, "steam" ]);
    platformEntries = platformEntries.concat(shortcuts.map((shortcut) => { return [ shortcut.appid.toString(), "nonsteam" ]; }));
    platformEntries = platformEntries.concat([ ...games, ...manualGames ].map((game) => { return [ game.appid.toString(), "steam" ]; }));
    const platformIdMap = Object.fromEntries(platformEntries);

    const shortcutNamesMap = Object.fromEntries(AppController.getUniqueShortcutNames(shortcuts));

    let numSkipped: number | null;

    try {
      numSkipped = await RustInterop.exportGridsToZip(get(activeUserId).toString(), platformIdMap, shortcutNamesMap, AppController.getLibraryIcons());
    } catch (e: any) {
      get(showErrorSnackbar)({ message: t("Export failed.") });
      LogController.error(`Export failed. ${e}`);
      return;
    }

    if (numSkipped !== null) {
      get(showInfoSnackbar)({ message: numSkipped === 0 ? t("Export successful") : t("Exported, skipped {0} image(s) of unknown games", numSkipped) });
      LogController.log("Successfully exported user's grids.");
    } else {
      LogController.log("Export grids cancelled.");
    }
  }

  /**
   * Shows the game search modal and returns the result.
   * @param defaultName The currently selected game name.
   * @returns A promise resolving to a tuple of [gameName, gameId] or null, based on the user's selection.
   */
  static async getIdForSearchQuery(defaultName: string): Promise<SGDBGame | null> {
    return new Promise<SGDBGame | null>((resolve) => {
      gameSearchModalDefault.set(defaultName);
      gameSearchModalSelect.set((game: SGDBGame) => {
        resolve(game);
      });
      gameSearchModalCancel.set(() => resolve(null));
      showGameSearchModal.set(true);
    });
  }

  /**
   * Looks through the grids in the user's grid folder, and deletes any for games that no longer exist.
   * @param preset The selected preset for cleaning.
   * @param selectedGameIds The list of ids of games to delete grids for.
   */
  static async cleanDeadGrids(preset: "clean" | "custom", selectedGameIds: string[], ): Promise<void> {
    if (AppController.isLoadingGames()) return;

    if (preset === "clean") {
      if (!AppController.areGamesLoaded()) return;

      if (!SteamController.knowsInstalledApps) {
        get(showErrorSnackbar)({ message: t("Steam's list of installed games can't be read, nothing was deleted") });
        LogController.warn("Skipped cleaning, because the installed games are unknown.");
        return;
      }

      if (!SteamController.knowsAllApps) {
        const shouldContinue = await DialogController.ask(
          "Your List of Games Might Be Incomplete",
          "WARNING",
          SteamController.usedSteamAPI
            ? t("The list from the Steam API lacks games of your Steam family and free games that you have never played. Artwork of games that aren't listed or installed will be permanently deleted. Do you want to continue?")
            : t("Steam Art Manager could only find games that you have already played. Artwork of all other games will be permanently deleted. Going online with a Steam API key gives you the full list. Do you want to continue?"),
          t("Yes"),
          t("No")
        );
        if (!shouldContinue) return;
      }
    }

    const userId = get(activeUserId).toString();
    // ? Shortcuts might have been added since the app was started.
    const currentShortcuts: SteamShortcut[] = Object.values(await RustInterop.readShortcutsVdf(userId));
    const appids = [
      ...SteamController.knownSteamAppIds,
      ...get(steamGames).map((game) => game.appid.toString()),
      ...get(nonSteamGames).map((game) => game.appid.toString()),
      ...get(savedManualGames).map((game) => game.appid.toString()),
      ...currentShortcuts.map((shortcut) => shortcut.appid.toString()),
    ];

    const conflicts = await RustInterop.cleanGrids(userId, preset as string, appids, selectedGameIds);
    await AppController.reloadGrids();
    await AppController.updateDeletedShortcutIcons();

    if ("error" in conflicts) {
      get(showErrorSnackbar)({ message: t("Cleaning failed.") });
      LogController.error(`Cleaning failed. ${conflicts.error}`);
    } else if (conflicts.length > 0) {
      cleanConflicts.set(conflicts);
      showCleanConflictDialog.set(true);
    } else {
      get(showInfoSnackbar)({ message: t("Finished cleaning") });
      LogController.log("Finished cleaning");
    }
  }

  /**
   * Gets the steam apps with start menu tiles.
   * @returns A record of appid -> iconPath.
   */
  static async getAppTiles(): Promise<Record<string, string>> {
    return await RustInterop.getAppsWithTiles();
  }

  /**
   * Updates the current app tiles to their app icons.
   * @param appIconsPaths The record of appid -> iconPath.
   * @param appTilePaths The record of appid -> tilePath.
   * @returns An array containing the ids of any tiles that failed to be updated.
   */
  static async updateAppTiles(appIconsPaths: Record<string, string>, appTilePaths: Record<string, string>): Promise<string[]> {
    return await RustInterop.writeAppTiles(appIconsPaths, appTilePaths);
  }

  /**
   * Function run on app closing/refreshing.
   * ? Logging complete.
   */
  static async destroy(): Promise<void> {
    await CacheController.destroy();
    SettingsController.destroy();
    LogController.log("App destroyed.");
  }

  /**
   * Checks if the app can go online, goes online if so, otherwise notifies the user.
   * ? Logging complete.
   */
  static async tryGoOnline(): Promise<void> {
    LogController.log("Attempting to go online...");
    if (navigator.onLine) {
      isOnline.set(true);
      get(showInfoSnackbar)({ message: t("Now Online") });
      LogController.log("Attempted succeeded. Now online.");

      // ? The list of games is only complete if it was loaded while being online.
      if (get(loadingGames) || (get(needsSteamKey) && !get(useCEFInjection))) return;

      const shouldReload = !get(canSave) || await DialogController.ask(
        "Now Online",
        "WARNING",
        `${t("Would you like to reload your games to get the full list?")} ${t("Your unsaved changes will be lost.")}`,
        t("Yes"),
        t("No")
      );
      if (shouldReload) await AppController.reloadSteamGames();
    } else {
      get(showErrorSnackbar)({ message: t("Can't go online.") });
      LogController.log("Attempt failed. Continuing in offline mode.");
    }
  }

  /**
   * Reloads the app.
   * ? Logging complete.
   */
  static async reload(): Promise<void> {
    await restartApp(AppController.saveChanges.bind(AppController));
  }

  /**
   * Prompts the user to decide if they want to continue offline.
   * @returns A promise resolving to the user's decisions.
   * ? Logging complete.
   */
  static async promptOffline(): Promise<boolean> {
    LogController.log("Notifying user that they are offline...");
    return await DialogController.ask(
      "No Internet Connection",
      "WARNING",
      t("You are offline. Steam Art Manager won't work properly/fully. Do you want to continue?"),
      t("Yes"),
      t("No")
    );
  }

  /**
   * Changes the currently selected steam user.
   * @param userId The id of the new user.
   * ? Logging complete.
   */
  static async changeSteamUser(userId: string): Promise<void> {
    const users = get(steamUsers);
    const user = Object.values(users).find((user) => user.id32 === userId)!;
    const oldUserId = get(activeUserId).toString();

    if (userId !== oldUserId) {
      const shouldContinue = await DialogController.ask(
        "Confirm user change",
        "WARNING",
        t("Switching users will discard your changes, are you sure you want to continue?"),
        t("Yes"),
        t("No")
      );

      if (shouldContinue) {
        AppController.discardChanges();
        canSave.set(false);

        activeUserId.set(parseInt(userId));
        SettingsController.set("steamUserId", userId);
        selectedGameAppId.set("");

        // ? The previous user's data must never be saved for the new user.
        SteamController.loadedApps = [];
        for (const store of [ steamGames, nonSteamGames, steamShortcuts, originalSteamShortcuts ]) store.set([]);
        for (const store of [ appLibraryCache, originalAppLibraryCache, unfilteredLibraryCache, steamLogoPositions, originalLogoPositions ]) store.set({});

        const steamApiKeyMapSetting = SettingsController.get<Record<string, string>>("steamApiKeyMap");
        if (steamApiKeyMapSetting[userId] && steamApiKeyMapSetting[userId] !== "") {
          steamKey.set(steamApiKeyMapSetting[userId]);
          needsSteamKey.set(false);
        } else {
          steamKey.set("");
          needsSteamKey.set(true);
          await DialogController.message(
            "Missing Steam API Key",
            "INFO",
            t("No Steam Key found for this user. Consider adding one in settings."),
            t("Close")
          );
        }

        AppController.loadGames().then(() => {
          LogController.log(`Switched user to ${user.AccountName} id: ${userId}.`);
        });
      } else {
        LogController.log(`Cancelled user switch to ${user.AccountName} id: ${userId}.`);
      }
    } else {
      LogController.log(`New user id ${userId} matched old id ${oldUserId}.`);
    }
  }

  /**
   * Reloads the Steam apps. Discards unsaved changes.
   */
  static async reloadSteamGames(): Promise<void> {
    canSave.set(false);
    await AppController.loadGames();
  }
}