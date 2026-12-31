import { english, t } from "@i18n";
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
import { path } from "@tauri-apps/api";
import * as fs from "@tauri-apps/plugin-fs";

import { RequestError, SGDB } from "@models";
import { appLibraryCache, canSave, dbFilters, dowloadingGridId, gridType, manualSteamGames, nonSteamGames, Platforms, requestTimeoutLength, showErrorSnackbar, showInfoSnackbar, steamGames, steamGridDBKey, steamGridSearchCache, steamShortcuts, userSelectedGrids, type DBFilters } from "@stores/AppState";
import { batchApplyMessage, batchApplyProgress, batchApplyWasCancelled, showBatchApplyProgress } from "@stores/Modals";
import { GridTypes, type GameStruct, type GridResults, type SGDBGame, type SGDBImage, type SteamShortcut } from "@types";
import { gridTypePlural } from "@utils";
import { get, type Unsubscriber } from "svelte/store";
import { LogController } from "./utils/LogController";
import { RustInterop } from "./utils/RustInterop";


/**
 * Logs to the app's log file or the batch file.
 * @param message The message to log.
 * @param useCoreFile Whether or not to log to the core file.
 */
function logToFile(message: string, useCoreFile: boolean): void {
  if (useCoreFile) {
    LogController.log(message);
  } else {
    LogController.batchApplyLog(message);
  }
}

/**
 * Logs a warning to the app's log file or the batch file.
 * @param message The message to log.
 * @param useCoreFile Whether or not to log to the core file.
 */
function logWarnToFile(message: string, useCoreFile: boolean): void {
  if (useCoreFile) {
    LogController.warn(message);
  } else {
    LogController.batchApplyWarn(message);
  }
}

/**
 * Logs an error to the app's log file or the batch file.
 * @param message The message to log.
 * @param useCoreFile Whether or not to log to the core file.
 */
function logErrorToFile(message: string, useCoreFile: boolean): void {
  if (useCoreFile) {
    LogController.error(message);
  } else {
    LogController.batchApplyError(message);
  }
}

/**
 * Controller class for handling caching of requests.
 */
export class CacheController {
  static readonly SGDB_GRID_RESULT_LIMIT = 50;
  private static appCacheDirPath: string;
  private static gridCacheDirPath: string;
  private static selectedGridCacheDirPath: string;

  private static steamGridSteamAppIdMap: Record<string, SGDBGame> = {};

  static apiKeyUnsub: Unsubscriber | undefined;
  static client?: SGDB;
  static key?: string;

  /**
   * Creates a directory if it does not exist.
   * @param path The path to check.
   * @param dirName The name to output in the logging statements.
   */
  private static async createDirIfNotExists(path: string, dirName: string): Promise<void> {
    try {
      if (!(await fs.exists(path))) {
        await fs.mkdir(path, { recursive: true });
        // LogController.log(`Created ${dirName} dir.`);
      } else {
        // LogController.log(`Found ${dirName} dir.`);
      }
    } catch(e: any) {
      LogController.error(typeof e === "string" ? e : e.message);
      get(showInfoSnackbar)({ message: t("Unable to add {0} dir to scope", dirName) });
    }
  }

  /**
   * Initializes the CacheController.
   * ? Logging complete.
   */
  static async init(): Promise<void> {
    // LogController.log("Initializing CacheController...");
    
    this.appCacheDirPath = await path.appCacheDir();
    await this.createDirIfNotExists(this.appCacheDirPath, "cache");

    this.gridCacheDirPath = await path.join(this.appCacheDirPath, "grids");
    try {
      // ? Deleting takes a while if there are many images, so they are only moved out of the way here.
      if (await fs.exists(this.gridCacheDirPath)) await fs.rename(this.gridCacheDirPath, `${this.gridCacheDirPath}-old-${Date.now()}`);
    } catch (e: any) {
      LogController.warn(`Failed to clear the cache. Error: ${e?.message ?? e}`);
    }
    await this.createDirIfNotExists(this.gridCacheDirPath, "grids cache");

    this.selectedGridCacheDirPath = await path.join(this.appCacheDirPath, "selected-grids");
    await this.createDirIfNotExists(this.selectedGridCacheDirPath, "selected grids cache");
    
    const capsuleCacheDir = await path.join(this.gridCacheDirPath, GridTypes.CAPSULE);
    await this.createDirIfNotExists(capsuleCacheDir, "Capsule cache");

    const wideCapsuleCacheDir = await path.join(this.gridCacheDirPath, GridTypes.WIDE_CAPSULE);
    await this.createDirIfNotExists(wideCapsuleCacheDir, "Wide Capsule cache");

    const heroCacheDir = await path.join(this.gridCacheDirPath, GridTypes.HERO);
    await this.createDirIfNotExists(heroCacheDir, "Hero cache");

    const logoCacheDir = await path.join(this.gridCacheDirPath, GridTypes.LOGO);
    await this.createDirIfNotExists(logoCacheDir, "Logo cache");

    const iconCacheDir = await path.join(this.gridCacheDirPath, GridTypes.ICON);
    await this.createDirIfNotExists(iconCacheDir, "Icon cache");

    this.apiKeyUnsub = steamGridDBKey.subscribe((key) => {
      if (key !== "") {
        this.client = new SGDB(key);
        this.key = key;
      } else {
        this.client = undefined;
        this.key = undefined;
      }
    });
    
    LogController.log("Initialized CacheController.");
    this.removeOldCaches();
  }

  /**
   * Deletes the cached images of previous starts. Closing the app doesn't leave enough time for this.
   */
  private static async removeOldCaches(): Promise<void> {
    try {
      for (const entry of await fs.readDir(this.appCacheDirPath)) {
        if (!entry.name.startsWith("grids-old-")) continue;

        const oldPath = await path.join(this.appCacheDirPath, entry.name);
        await fs.remove(oldPath, { recursive: true }).catch((e: any) => LogController.warn(`Failed to remove ${oldPath}. Error: ${e?.message ?? e}`));
      }
    } catch (e: any) {
      LogController.warn(`Failed to remove old caches. Error: ${e?.message ?? e}`);
    }
  }

  /**
   * Gets a image from steamGrid's cdn.
   * @param gridId The id of the grid that's being fetched.
   * @param imageURL The url of the image to get.
   * @param useCoreFile Whether or not to log to the core log file.
   * @param type The type of the grid. Defaults to the selected one.
   * ? Logging complete.
   */
  static async getGridImage(gridId: string, imageURL: string, useCoreFile = true, type = get(gridType)): Promise<string> {
    const requestTimeout = get(requestTimeoutLength);
    // logToFile(`Fetching image ${imageURL}...`, useCoreFile);
    const fileName = imageURL.substring(imageURL.lastIndexOf("/") + 1);
    const localImagePath = await path.join(this.gridCacheDirPath, type, fileName);

    if (!(await fs.exists(localImagePath))) {
      logToFile("Fetching image from API.", useCoreFile);

      dowloadingGridId.set(gridId);
      const status = await RustInterop.downloadGrid(imageURL, localImagePath, requestTimeout);

      dowloadingGridId.set("");

      switch (status) {
        case "success":
          LogController.log(`Request for ${imageURL} succeeded.`);
          break;
        case "timedOut":
          get(showErrorSnackbar)({ message: t("Grid requested timed out") });
          logWarnToFile(`Request for ${imageURL} timed out after ${requestTimeout / 1000} seconds.`, useCoreFile);
          return "";
        case "failed":
          get(showErrorSnackbar)({ message: t("Failed to set grid.") });
          logWarnToFile(`Request for ${imageURL} failed.`, useCoreFile);
          return "";
      }
    } else {
      logToFile("Cache found. Fetching image from local file system.", useCoreFile);
    }
    
    return localImagePath;
  }

  /**
   * Gets the path of the copy that is kept of a selected grid.
   */
  private static async getSelectedGridPath(appId: string, type: GridTypes, imageURL: string): Promise<string> {
    // ? "?" is not allowed in file names.
    const fileName = imageURL.substring(imageURL.lastIndexOf("/") + 1).split("?")[0];
    return await path.join(this.selectedGridCacheDirPath, appId, type, fileName);
  }

  /**
   * Uses the copy of a grid that was selected before, so that it doesn't have to be downloaded again.
   */
  static async restoreSelectedGrid(appId: string, type: GridTypes, imageURL: string): Promise<void> {
    const selectedPath = await this.getSelectedGridPath(appId, type, imageURL);
    const cachePath = await path.join(this.gridCacheDirPath, type, imageURL.substring(imageURL.lastIndexOf("/") + 1));

    if (await fs.exists(selectedPath) && !(await fs.exists(cachePath))) await RustInterop.copyCachedGrid(selectedPath, cachePath);
  }

  static async cacheSelectedGrid(appId: string, type: GridTypes, image: SGDBImage, localPath: string): Promise<void> {
    const selectedGrids = get(userSelectedGrids);
    const destPath = await this.getSelectedGridPath(appId, type, image.url.toString());
    await RustInterop.copyCachedGrid(localPath, destPath);

    selectedGrids[appId] = selectedGrids[appId] ?? {}
    selectedGrids[appId][type] = selectedGrids[appId][type] ?? []
    if (!selectedGrids[appId][type].some((grid) => grid.id === image.id)) {
      selectedGrids[appId][type].push(structuredClone(image));
    }

    userSelectedGrids.set({ ...selectedGrids });
  }

  static async cacheOriginalAsset(appid: string, imageURL: string, type: string): Promise<string> {
    const requestTimeout = get(requestTimeoutLength);
    // logToFile(`Fetching image ${imageURL}...`, useCoreFile);
    const fileName = appid + "-original-" + imageURL.substring(imageURL.lastIndexOf("/") + 1);
    const localImagePath = await path.join(this.gridCacheDirPath, type, fileName);

    if (!(await fs.exists(localImagePath))) {
      logToFile("Fetching image from API.", true);

      const status = await RustInterop.downloadGrid(imageURL, localImagePath, requestTimeout);

      switch (status) {
        case "success":
          LogController.log(`Request for ${imageURL} succeeded.`);
          break;
        case "timedOut":
          get(showErrorSnackbar)({ message: t("Grid requested timed out") });
          logWarnToFile(`Request for ${imageURL} timed out after ${requestTimeout / 1000} seconds.`, true);
          return "";
        case "failed":
          get(showErrorSnackbar)({ message: t("Failed to set grid.") });
          logWarnToFile(`Request for ${imageURL} failed.`, true);
          return "";
      }
    } else {
      logToFile("Cache found. Fetching image from local file system.", true);
    }
    
    return localImagePath;
  }

  /**
   * Gets the grids for a non steam game.
   * @param steamGridAppId The sgdb appId of the app to get.
   * @param type The selected grid type.
   * @param page The page of grids to fetch.
   * @param filters The DB Filters to use.
   * @param useCoreFile Whether or not to use the core log file.
   * @returns A promise resolving to a list of grids.
   * ? Logging complete.
   */
  static async fetchGridsForGame(steamGridAppId: number, type: GridTypes, page: number, filters: DBFilters, useCoreFile: boolean): Promise<GridResults> {
    try {
      logToFile(`Need to fetch page ${page} of ${type} for ${steamGridAppId}.`, useCoreFile);

      const targetFilters = filters[type];
      const gridStyles = Object.keys(targetFilters.styles).filter((style) => targetFilters.styles[style]);
      const dimensions = (type !== GridTypes.LOGO && type !== GridTypes.ICON) ? Object.keys(targetFilters.dimensions!).filter((dimension) => targetFilters.dimensions![dimension]) : undefined;
      const mimes = Object.keys(targetFilters.mimes).filter((imgType) => targetFilters.mimes[imgType]);
      const animationTypes = Object.keys(targetFilters.types).filter((gridType) => targetFilters.types[gridType]);

      
      const oneoftag = targetFilters.oneoftag
      const humor = oneoftag.humor;
      const epilepsy = oneoftag.epilepsy;
      const nsfw = oneoftag.nsfw;
      const untagged = oneoftag.untagged;
      
      const isHumorOnly = humor && !epilepsy && !nsfw
      const isEpilepsyOnly = !humor && epilepsy && !nsfw
      const isNSFWOnly = !humor && !epilepsy && nsfw

      const isSingleTag = isHumorOnly || isEpilepsyOnly || isNSFWOnly

      const tags: string[] = []

      if (!untagged) {
        if (nsfw) tags.push("nsfw")
        if (epilepsy) tags.push("epilepsy")
        if (humor) tags.push("humor")
      }
    
      // * SGDB Tag Values
      // ! TRUE means ONLY grids with this tag
      // ! FALSE means EXCLUDE grids with this tag
      // ! ANY means include both

      // @ts-expect-error This will always be a function on this.client
      const gridResults: GridResults = await this.client[`get${type.includes("Capsule") ? "Grid": (type === GridTypes.HERO ? "Heroe" : type)}sById`](
        steamGridAppId,
        gridStyles,
        dimensions,
        mimes,
        animationTypes,
        nsfw ? isSingleTag && !untagged ? "true" : "any" : "false",
        humor ? isSingleTag && !untagged ? "true" : "any" : "false",
        epilepsy ? isSingleTag && !untagged ? "true" : "any" : "false",
        tags,
        page
      );
      
      const query = `"${type === GridTypes.HERO ? "Heroe" : type}s for SGDB ${steamGridAppId}"`;
      if (gridResults.images.length > 0) {
        if (useCoreFile) {
          LogController.log(`Query: ${query}. Result: ${gridResults.images.length} grids.`);
        } else {
          LogController.batchApplyLog(`Query: ${query}. Result: ${gridResults.images.length} grids.`);
        }
      } else {
        if (useCoreFile) {
          LogController.log(`Query: ${query}. Result: no grids.`);
        } else {
          LogController.batchApplyLog(`Query: ${query}. Result: no grids.`);
        }
      }
      
      return gridResults;
    } catch (e: any) {
      logErrorToFile(`Error fetching grids for game: ${steamGridAppId}. Error: ${e.message}.`, useCoreFile);
      get(showErrorSnackbar)({ message: t("Error fetching grids for game.") });
      return {
        images: [],
        page: 0,
        total: 0,
      };
    }
  }

  /**
   * Gets the sgdb game id for the provided game.
   * @param appId The id of the app to fetch.
   * @param gameName The name of the game to fetch grids for.
   * @param selectedPlatform The game's platforms.
   * @param useCoreFile Whether or not to use the core log file.
   * @param isCustomName Whether the app name is custom or not.
   * @returns A promise resolving to the grids.
   * ? Logging complete.
   */
  static async chooseSteamGridGameId(appId: string, gameName: string, selectedPlatform: Platforms, useCoreFile: boolean, isCustomName?: boolean): Promise<string> {
    logToFile(`Finding SGDB game for ${appId}...`, useCoreFile);

    const type = get(gridType);
    const searchCache = get(steamGridSearchCache);

    let results = searchCache[appId];

    if (!results) {
      try {
        results = await this.client!.searchGame(gameName);
        searchCache[appId] = results;
      } catch (e: any) {
        logErrorToFile(`Error searching for game on SGDB. Game: ${gameName}. Platform: ${selectedPlatform}. Error: ${e.message}.`, useCoreFile);
        get(showErrorSnackbar)({ message: t("Error searching for game on SGDB.") });
        return "None";
      }
    }

    let chosenResult: SGDBGame | undefined;
    
    if (selectedPlatform === Platforms.STEAM && !isCustomName) {
      let gameInfo = this.steamGridSteamAppIdMap[appId];

      if (!gameInfo) {
        try {
          gameInfo = await this.client!.getGameBySteamAppId(parseInt(appId));
          this.steamGridSteamAppIdMap[appId] = gameInfo;
        } catch (e: any) {
          logErrorToFile(`Error getting game from SGDB by steam id. Game: ${gameName}. AppId: ${appId}. Error: ${e.message}.`, useCoreFile);
          get(showErrorSnackbar)({ message: t("Error getting game from SGDB.") });
          return "None";
        }
      }
      
      chosenResult = results.find((game) => game.id === gameInfo.id);
      
      // ? The search by name doesn't always contain the right game, the Steam app id is exact.
      if (!chosenResult) {
        chosenResult = gameInfo;
        searchCache[appId] = [ gameInfo, ...results ];
      }
    } else {
      chosenResult = results.find((game) => game.name === gameName);
      if (!chosenResult && results.length > 0) chosenResult = results[0];
    }

    if (chosenResult?.id) {
      steamGridSearchCache.set(searchCache);
      return chosenResult.id.toString();
    } else {
      logToFile(`No results for ${type} for ${gameName}.`, useCoreFile);
      return "None";
    }
  }

  /**
   * Gets the current type of grid for the provided app id.
   * @param appId The id of the app to fetch.
   * @param useCoreFile Whether or not to use the core log file.
   * @param selectedSteamGridId Optional id of the current steamGridGame.
   * @param type The grid type to fetch.
   * @param page The page of grids to fetch.
   * @param filters The DB Filters to use.
   * @returns A promise resolving to the grids.
   * ? Logging complete.
   */
  static async fetchGrids(appId: string, useCoreFile: boolean, selectedSteamGridId: string, type: GridTypes, page: number, filters: DBFilters): Promise<GridResults> {
    logToFile(`Fetching grids for game ${appId}...`, useCoreFile);
    return await this.fetchGridsForGame(parseInt(selectedSteamGridId), type, page, filters, useCoreFile);
  }

  /**
   * Searches SGDB for the provided query.
   * @param query The search query to use.
   * @returns A promise resolving to the results array, or null if the request timed out.
   */
  static async searchForGame(query: string): Promise<SGDBGame[] | null> {
    try {
      return await this.client!.searchGame(query);
    } catch (e: any) {
      const error = e as RequestError;
      LogController.warn(`SGDB Search Request "${query}" timed out. Message: ${error.message}`);
      return null;
    }
  }

  /**
   * Gets the steam appid for the provided SGDB game.
   * @param game The game to use.
   * @returns A promise resolving to the appid, or null if not found.
   */
  static async getAppidForSGDBGame(game: SGDBGame): Promise<string | null> {
    try {
      const res = await this.client!.getGameById(game.id, { platformdata: [ "steam" ] });
      
      if (res && res.external_platform_data?.steam?.length! > 0) {
        const id = res.external_platform_data?.steam![0].id;
        
        if (id) return id;
      }
      
      return null;
    } catch (e: any) {
      const error = e as RequestError;
      LogController.warn(`SGDB Appid Request "${game.id}" does not have a steam appid. Message: ${error.message}`);
      return null;
    }
  }

  /**
   * Batch applies grids to the provided games.
   * @param appIds The list of ids.
   * @param allGridTypes Whether to include all grid types.
   * ? Logging Complete.
   */
  static async batchApplyGrids(appIds: string[], allGridTypes: boolean): Promise<void> {
    LogController.batchApplyLog(`Starting batch apply for ${appIds.length} games...`);
    LogController.batchApplyLog("\n");
    
    const steamGameList = get(steamGames);
    const manualSteamGameList = get(manualSteamGames);
    const steamGameNameEntries = [ ...steamGameList, ...manualSteamGameList ].map((game: GameStruct) => [ game.appid, game.name ]);
    const steamGameNameMap = Object.fromEntries(steamGameNameEntries);

    const nonSteamGamesList = get(nonSteamGames);
    const nonSteamGameNameEntries = nonSteamGamesList.map((game: GameStruct) => [ game.appid, game.name ]);
    const nonSteamGameNameMap = Object.fromEntries(nonSteamGameNameEntries);

    const gridsCopy = structuredClone(get(appLibraryCache));
    const shortcutsCopy = structuredClone(get(steamShortcuts));
    const filters = get(dbFilters);

    batchApplyWasCancelled.set(false);
    batchApplyProgress.set(0);

    let numFinished = 0;
    let totalGrids = appIds.length;
    let shortcutsNeedUpdate = false;
    let wasCancelled = false;

    let selectedGridTypes: GridTypes[] = [get(gridType)]

    if (allGridTypes) {
      selectedGridTypes = [GridTypes.CAPSULE, GridTypes.WIDE_CAPSULE, GridTypes.HERO, GridTypes.LOGO, GridTypes.ICON];
      totalGrids = appIds.length * 5;
    }

    for (const selectedGridType of selectedGridTypes) {
      for (const appid of appIds) {
        if (get(batchApplyWasCancelled)) {
          wasCancelled = true;
          break;
        } else {
          const appidInt = parseInt(appid);
          let gameName: string;
          let isSteamGame = true;
          let message: (translate: typeof t) => string;

          if (steamGameNameMap[appid]) {
            gameName = steamGameNameMap[appid];
          } else {
            isSteamGame = false;
            gameName = nonSteamGameNameMap[appid];
          }

          try {
            const sgdbGameId = await this.chooseSteamGridGameId(appid, gameName, isSteamGame ? Platforms.STEAM : Platforms.NON_STEAM, false);
            const grids = await this.fetchGrids(appid, false, sgdbGameId, selectedGridType, 0, filters);
            const filtered = grids.images;
          
            if (filtered.length > 0) {
              const grid = filtered[0];

              // @ts-ignore
              if (!gridsCopy[appid]) gridsCopy[appid] = {};
            
              let imgUrl = grid.url.toString();
              if (imgUrl.endsWith("?")) imgUrl = imgUrl.substring(0, imgUrl.length - 1);

              const localPath = await this.getGridImage(appid, imgUrl, false);
            
              if (localPath) {
                if (!isSteamGame && selectedGridType === GridTypes.ICON) {
                  const shortcut = shortcutsCopy.find((s: SteamShortcut) => s.appid === appidInt);
                  if (shortcut) {
                    shortcutsNeedUpdate = true;
                    shortcut.icon = localPath;
                  }
                }
    
                gridsCopy[appid][selectedGridType] = localPath;
              
                message = (translate) => translate("Applied {0} to {1}.", translate(selectedGridType), gameName);
              } else {
                message = (translate) => translate("Failed to apply {0} to {1}.", translate(selectedGridType), gameName);
              }
            } else {
              message = (translate) => translate("No {0} with these filters for {1}.", translate(gridTypePlural(selectedGridType)), gameName);
            }
          } catch (e: any) {
            // ? One game must not stop the whole batch.
            message = (translate) => translate("Failed to apply {0} to {1}. Error: {2}", translate(selectedGridType), gameName, `${e?.message ?? e}`);
          }

          batchApplyMessage.set(message(t));
          LogController.batchApplyLog(message(english));
          LogController.batchApplyLog("\n");

          numFinished++;
          batchApplyProgress.set((numFinished / totalGrids) * 100);
        }
      }
    }

    // ? It could have been cancelled during the last grid.
    if (wasCancelled || get(batchApplyWasCancelled)) {
      get(showInfoSnackbar)({ message: t("Batch Apply Cancelled.") });
      LogController.batchApplyLog("Batch Apply Cancelled.");
      showBatchApplyProgress.set(false);
      batchApplyProgress.set(0);
      batchApplyMessage.set("Starting batch job...");
      batchApplyWasCancelled.set(false);
    } else {
      appLibraryCache.set(gridsCopy);
      
      if (shortcutsNeedUpdate) steamShortcuts.set(shortcutsCopy);

      canSave.set(true);

      get(showInfoSnackbar)({ message: t("Batch Apply Complete.") });
      LogController.batchApplyLog("\n");
      LogController.batchApplyLog(`Finished batch apply for ${appIds.length} games.`);
    }
  }

  /**
   * Empties the grids cache.
   * ? Logging complete.
   */
  private static async invalidateCache(): Promise<void> {
    // LogController.log("Clearing cache...");
    await fs.remove(this.gridCacheDirPath, { recursive: true });
    LogController.log("Cleared cache.");
  }

  /**
   * Empties the selected grids cache.
   * ? Logging complete.
   */
  static async invalidateSelectedCache(): Promise<void> {
    if (await fs.exists(this.selectedGridCacheDirPath)) await fs.remove(this.selectedGridCacheDirPath, { recursive: true });
    userSelectedGrids.set({});
    LogController.log("Cleared selected grids cache.");
  }
  
  /**
   * Function to run when the app closes.
   * ? Logging complete.
   */
  static async destroy() {
    // LogController.log("Destroying CacheController...");
    if (this.apiKeyUnsub) this.apiKeyUnsub();
    await this.invalidateCache();
    LogController.log("CacheController destroyed.");
  }
}