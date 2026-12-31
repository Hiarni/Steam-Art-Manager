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
import { Platforms, activeUserId, appLibraryCache, autoGenLogoPos, cacheSelectedGrids, canSave, currentPlatform, customGameNames, gridType, isOnline, loadingGames, manualSteamGames, needsSGDBAPIKey, needsSteamKey, nonSteamGames, originalAppLibraryCache, originalLogoPositions, originalSteamShortcuts, selectedGameAppId, selectedGameName, showErrorSnackbar, showInfoSnackbar, steamGames, steamKey, steamLogoPositions, steamShortcuts, steamUsers, unfilteredLibraryCache } from "@stores/AppState";
import { cleanConflicts, gameSearchModalCancel, gameSearchModalDefault, gameSearchModalSelect, gridModalInfo, showCleanConflictDialog, showGameSearchModal, showGridModal, showSettingsModal } from "@stores/Modals";
import { GridTypes, type ChangedPath, type LogoPinPositions, type SGDBGame, type SGDBImage, type SteamLogoConfig, type SteamShortcut } from "@types";
import { restartApp } from "@utils";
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
    allowHTML: true,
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

  /**
   * Loads the active user's games.
   */
  private static async loadGames(): Promise<void> {
    const currentLoad = ++AppController.latestLoad;
    loadingGames.set(true);

    try {
      await SteamController.getUserApps();
    } catch (e: any) {
      get(showErrorSnackbar)({ message: "Failed to load games" });
      LogController.error(`Failed to load games. Error: ${e?.message ?? e}`);
    } finally {
      if (currentLoad === AppController.latestLoad) loadingGames.set(false);
    }
  }

  /**
   * Saves the current changes
   * @returns Whether the changes were saved.
   * ? Logging complete.
   */
  static async saveChanges(): Promise<boolean> {
    LogController.log("Saving changes...");

    const unfilteredCache = get(unfilteredLibraryCache);
    const originalCache = get(originalAppLibraryCache);
    const libraryCache = get(appLibraryCache);
    const shortcuts = get(steamShortcuts);
    const shortcutIds = Object.values(shortcuts).map((shortcut) => shortcut.appid.toString());

    const shortcutEntries = shortcuts.map((shortcut) => [ shortcut.appid, shortcut.icon ]);
    const shortcutIcons = Object.fromEntries(shortcutEntries);

    const originalIconEntries = get(originalSteamShortcuts).map((shortcut) => [ shortcut.appid, shortcut.icon ]);
    const originalShortcutIcons = Object.fromEntries(originalIconEntries);

    const originalLogoPos = get(originalLogoPositions);
    let steamLogoPos = get(steamLogoPositions);
    const logoPosStrings: Record<string, string> = {};

    if (get(autoGenLogoPos)) {
      const newLogoPositions = {...steamLogoPos}
      const autoGenPositions: Record<string, SteamLogoConfig> = {}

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

    const changedPaths = await RustInterop.saveChanges(get(activeUserId).toString(), libraryCache, originalCache, shortcutIcons, originalShortcutIcons, logoPosStrings);
    
    if ((changedPaths as any).error !== undefined) {
      get(showErrorSnackbar)({ message: "Changes failed." });
      LogController.error(`Changes failed. ${(changedPaths as { error: string }).error}`);
      return false;
    } else {
      for (const changedPath of (changedPaths as ChangedPath[])) {
        const originalPath = unfilteredCache[changedPath.appId]?.[changedPath.gridType] ?? "";
        libraryCache[changedPath.appId][changedPath.gridType] = changedPath.targetPath === "REMOVE" ? originalPath : changedPath.targetPath;
        
        if (changedPath.gridType === GridTypes.ICON && shortcutIds.includes(changedPath.appId)) {
          const shortcut = shortcuts.find((s) => s.appid.toString() === changedPath.appId)!;
          shortcut.icon = changedPath.targetPath === "REMOVE" ? "" : changedPath.targetPath;
        }
      }
      originalAppLibraryCache.set(structuredClone(libraryCache));
      appLibraryCache.set(libraryCache);
      
      originalSteamShortcuts.set(structuredClone(shortcuts));
      steamShortcuts.set(shortcuts);

      let logoPosEntries = Object.entries(steamLogoPos);
      logoPosEntries = logoPosEntries.filter(([ _, logoPos ]) => {
        return logoPos?.logoPosition && logoPos.logoPosition.pinnedPosition !== "REMOVE";
      });

      const logoPos = Object.fromEntries(logoPosEntries);
      originalLogoPositions.set(structuredClone(logoPos));
      steamLogoPositions.set(structuredClone(logoPos));
      
      const skippedIcons = (changedPaths as ChangedPath[]).filter((path) => path.targetPath === "REMOVE" && path.sourcePath !== "REMOVE");
      
      if (skippedIcons.length > 0) {
        get(showErrorSnackbar)({ message: `Saved, but ${skippedIcons.length} icon(s) can't be set` });
        LogController.warn(`Steam has no icon to replace for: ${skippedIcons.map((path) => path.appId).join(", ")}.`);
      } else {
        get(showInfoSnackbar)({ message: "Changes saved" });
      }
      LogController.log("Saved changes.");
    }

    canSave.set(false);
    return true;
  }

  /**
   * Discards the current changes.
   * ? Logging complete.
   */
  static discardChanges(): void {
    const originalCache = get(originalAppLibraryCache);
    appLibraryCache.set(structuredClone(originalCache));

    const originalShortcuts = get(originalSteamShortcuts);
    steamShortcuts.set(structuredClone(originalShortcuts));

    const originalLogoCache = get(originalLogoPositions);
    steamLogoPositions.set(structuredClone(originalLogoCache));

    get(showInfoSnackbar)({ message: "Changes discarded" });
    LogController.log("Discarded changes.");
    
    canSave.set(false);
  }

  /**
   * Clears the cached grids.
   * ! Logging incomplete.
   */
  static async clearCachedGrids(): Promise<void> {
    const choice = await DialogController.ask("This Action can't be Undone!", "WARNING", "Clearing your cache will permanently delete these images. Are you sure?", "Yes", "No");

    if (choice) {
      await CacheController.invalidateSelectedCache();
      get(showInfoSnackbar)({ message: "Selected cache cleared" });
    }
  }

  /**
   * Discard changes for a given app.
   * @param appId The id of the app to clear changes for.
   */
  static discardChangesForGame(appId: string): void {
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

    get(showInfoSnackbar)({ message: "Changes discarded" });
    LogController.log(`Discarded changes for ${appId}.`);
    
    canSave.set(!((JSON.stringify(originalCache) === JSON.stringify(appCache)) && (JSON.stringify(originalLogoCache) === JSON.stringify(logoPositionCache))));
  }

  /**
   * Clears all custom grids for a given app.
   * @param appId The id of the app to clear art for.
   */
  static clearCustomArtForGame(appId: string): void {
    const appCache = get(appLibraryCache);
    const shortcuts = get(steamShortcuts);
    const platform = get(currentPlatform);

    if (platform === Platforms.NON_STEAM) {
      const shortcutToEdit = shortcuts.find((shortcut) => shortcut.appid.toString() === appId)!;
      shortcutToEdit.icon = "";
      steamShortcuts.set(structuredClone(shortcuts));
    }

    appCache[appId] = {
      "Capsule": "REMOVE",
      "Wide Capsule": "REMOVE",
      "Hero": "REMOVE",
      "Logo": "REMOVE",
      "Icon": "REMOVE"
    };
    appLibraryCache.set(structuredClone(appCache));

    get(showInfoSnackbar)({ message: "Cleared grids" });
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
   * Clears all custom grids.
   */
  static clearAllGrids(): void {
    const sGames = get(steamGames);
    const manualSGames = get(manualSteamGames);
    const nonSGames = get(steamShortcuts);
    const games = [ ...sGames, ...manualSGames, ...nonSGames ];

    const appCache = get(appLibraryCache);
    const shortcuts = get(steamShortcuts);

    for (const game of games) {
      const shortcutToEdit = shortcuts.find((shortcut) => shortcut.appid === game.appid);
      if (shortcutToEdit) shortcutToEdit.icon = "";
  
      appCache[game.appid] = {
        "Capsule": "REMOVE",
        "Wide Capsule": "REMOVE",
        "Hero": "REMOVE",
        "Logo": "REMOVE",
        "Icon": "REMOVE"
      };
    }
    
    steamShortcuts.set(structuredClone(shortcuts));
    appLibraryCache.set(structuredClone(appCache));

    get(showInfoSnackbar)({ message: "Cleared all grids" });
    LogController.log("Cleared all grids.");
    
    canSave.set(true);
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
   * ? Logging complete.
   */
  static setCustomArt(path: string, selectedGridType = get(gridType), selectedGameId = get(selectedGameAppId)): void {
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
  }

  /**
   * Sets the image for a game to the provided image.
   * @param image The grid to set.
   * ? Logging complete.
   */
  static async setSteamGridArt(image: SGDBImage): Promise<void> {
    const id = image.id.toString();
    const url = image.url;

    let imgUrl = url.toString();
    if (imgUrl.endsWith("?")) imgUrl = imgUrl.substring(0, imgUrl.length - 1);
    
    const selectedGameId = get(selectedGameAppId);
    const gameName = get(selectedGameName);
    const selectedGridType = get(gridType);

    const localPath = await CacheController.getGridImage(id, imgUrl);
    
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
    const entries = shortcuts.map((shortcut): [string, string] => [ shortcut.appid.toString(), shortcut.AppName ]);
    return entries.filter(([ _, name ]) => name && entries.filter((entry) => entry[1] === name).length === 1);
  }

  /**
   * Reloads the grids from the user's grid folder. Discards unsaved changes.
   */
  static async reloadGrids(): Promise<void> {
    await SteamController.getCacheData(get(steamGames), get(nonSteamGames));
  }

  /**
   * Prompts the user to select a .zip file containing steam game art.
   * ? Logging complete.
   */
  static async importGrids(): Promise<void> {
    LogController.log("Prompting user to grids.");
    const shortcuts = get(steamShortcuts);
    const idsMapEntries = AppController.getUniqueShortcutNames(shortcuts).map(([ shortcutId, name ]) => [ name, shortcutId ]);
    const shortcutIdsMap = Object.fromEntries(idsMapEntries);

    let succeeded: boolean;
    let iconsToSet: Record<string, string>;

    try {
      [ succeeded, iconsToSet ] = await RustInterop.importGridsFromZip(get(activeUserId).toString(), shortcutIdsMap);
    } catch (e: any) {
      get(showErrorSnackbar)({ message: "Import failed." });
      LogController.error(`Import failed. ${e}`);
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

      get(showInfoSnackbar)({ message: "Import successful" });
      LogController.log("Successfully imported user's grids.");
      
      await AppController.saveChanges();
      await AppController.reloadGrids();
    } else {
      LogController.log("Import grids cancelled.");
    }
  }

  /**
   * Exports the user's grids directory to a .zip file and prompts them to save.
   * ? Logging complete.
   */
  static async exportGrids(): Promise<void> {
    LogController.log("Prompting user to export.");
    const shortcuts = get(steamShortcuts);
    const games = get(steamGames);
    const manualGames = get(manualSteamGames);

    let platformEntries: [string, string][] = shortcuts.map((shortcut) => { return [ shortcut.appid.toString(), "nonsteam" ]; });
    platformEntries = platformEntries.concat([ ...games, ...manualGames ].map((game) => { return [ game.appid.toString(), "steam" ]; }));
    const platformIdMap = Object.fromEntries(platformEntries);

    const shortcutNamesMap = Object.fromEntries(AppController.getUniqueShortcutNames(shortcuts));

    let success: boolean;

    try {
      success = await RustInterop.exportGridsToZip(get(activeUserId).toString(), platformIdMap, shortcutNamesMap);
    } catch (e: any) {
      get(showErrorSnackbar)({ message: "Export failed." });
      LogController.error(`Export failed. ${e}`);
      return;
    }

    if (success) {
      get(showInfoSnackbar)({ message: "Export successful" });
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
    if (preset === "clean" && (get(loadingGames) || SteamController.knownSteamAppIds.length === 0)) {
      get(showErrorSnackbar)({ message: "Your games aren't loaded yet" });
      LogController.warn("Skipped cleaning, because the list of games is not loaded.");
      return;
    }

    const userId = get(activeUserId).toString();
    // ? Shortcuts might have been added since the app was started.
    const currentShortcuts: SteamShortcut[] = Object.values(await RustInterop.readShortcutsVdf(userId));
    const appids = [
      ...SteamController.knownSteamAppIds,
      ...get(steamGames).map((game) => game.appid.toString()),
      ...get(nonSteamGames).map((game) => game.appid.toString()),
      ...get(manualSteamGames).map((game) => game.appid.toString()),
      ...currentShortcuts.map((shortcut) => shortcut.appid.toString()),
    ];

    const conflicts = await RustInterop.cleanGrids(userId, preset as string, appids, selectedGameIds);
    await AppController.reloadGrids();

    if ("error" in conflicts) {
      get(showErrorSnackbar)({ message: "Cleaning failed." });
      LogController.error(`Cleaning failed. ${conflicts.error}`);
    } else if (conflicts.length > 0) {
      cleanConflicts.set(conflicts);
      showCleanConflictDialog.set(true);
    } else {
      get(showInfoSnackbar)({ message: "Finished cleaning" });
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
  static tryGoOnline(): void {
    LogController.log("Attempting to go online...");
    if (navigator.onLine) {
      isOnline.set(true);
      get(showInfoSnackbar)({ message: "Now Online" });
      LogController.log("Attempted succeeded. Now online.");
    } else {
      get(showErrorSnackbar)({ message: "Can't go online." });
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
      "You are offline. Steam Art Manager won't work properly/fully. Do you want to continue?",
      "Yes",
      "No"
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
        "Switching users will discard your changes, are you sure you want to continue?",
        "Yes",
        "No"
      );

      if (shouldContinue) {
        AppController.discardChanges();

        activeUserId.set(parseInt(userId));

        // ? The previous user's data must never be saved for the new user.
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
            "No Steam Key found for this user. Consider adding one in settings.",
            "Close"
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
   * Reloads the Steam apps.
   */
  static async reloadSteamGames(): Promise<void> {
    await AppController.loadGames();
  }
}