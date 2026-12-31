import { t } from "@i18n";
import { path } from "@tauri-apps/api";
import * as fs from "@tauri-apps/plugin-fs";
import { fetch } from "@tauri-apps/plugin-http";
import { exit } from "@tauri-apps/plugin-process";
import { get } from "svelte/store";

import { activeUserId, appLibraryCache, isOnline, needsSteamKey, nonSteamGames, originalAppLibraryCache, originalLogoPositions, originalSteamShortcuts, requestTimeoutLength, showErrorSnackbar, steamClientFilterData, steamGames, steamKey, steamLogoPositions, steamShortcuts, steamUsers, unfilteredLibraryCache, useCEFInjection } from "@stores/AppState";

import { LogController } from "./utils/LogController";
import { RustInterop } from "./utils/RustInterop";

import { CEFInjectionController } from "@controllers";
import { type AppInfoVdf, type GameStruct, type LibraryCacheEntry, type LocalConfigEntry, type SteamLogoConfig, type SteamShortcut } from "@types";
import { XMLParser } from "fast-xml-parser";
import { DialogController } from "./utils/DialogController";

export class SteamController {
  private static xmlParser = new XMLParser();

  /**
   * The ids of all apps that belong to the user, including those that aren't shown because they have no grids.
   */
  static knownSteamAppIds: string[] = [];

  /**
   * All loaded Steam apps, including those that aren't shown because they have no grids.
   */
  static loadedApps: GameStruct[] = [];

  /**
   * Whether the known apps include those that were never played.
   */
  static knowsAllApps = false;

  /**
   * Whether the known apps were loaded from the Steam API. It doesn't list everything, e.g. games of the family are missing.
   */
  static usedSteamAPI = false;

  /**
   * Whether the known apps include those that are installed.
   */
  static knowsInstalledApps = false;

  /**
   * Gets the ids of all installed apps. Remembers if Steam's list of them can't be read.
   */
  private static async getInstalledAppIds(): Promise<string[]> {
    const installedAppIds = await RustInterop.getInstalledAppIds();
    this.knowsInstalledApps = !!installedAppIds;
    return installedAppIds ?? [];
  }

  /**
   * Gets the name of a shortcut. Other programs write the key in different ways.
   */
  static getShortcutName(shortcut: any): string {
    return shortcut.AppName ?? shortcut.appName ?? shortcut.appname;
  }

  /**
   * Caches the steam game logo configs.
   * @param logoConfigPaths The list of logoConfig paths.
   * ? Logging complete.
   */
  private static async cacheLogoConfigs(logoConfigPaths: string[]): Promise<void> {
    const userId = get(activeUserId);
    const configs: Record<string, SteamLogoConfig> = {};

    for (const configPath of logoConfigPaths) {
      const fileName = await path.basename(configPath);
      const id = parseInt(fileName.substring(0, fileName.lastIndexOf(".")));

      if (!isNaN(id)) {
        try {
          const jsonContents = JSON.parse(await fs.readTextFile(configPath));
          if (jsonContents?.logoPosition) configs[id.toString()] = jsonContents;
        } catch (e: any) {
          LogController.warn(`Skipping logo position of ${id}. Error: ${e?.message ?? e}`);
        }
      }
    }

    // ? The user was switched while loading.
    if (get(activeUserId) !== userId) return;

    originalLogoPositions.set(structuredClone(configs));
    steamLogoPositions.set(structuredClone(configs));

    LogController.log(`Cached logo positions for ${Object.entries(configs).length} games.`);
  }

  /**
   * Gets the Steam grid cache data.
   * @param shortcuts The list of non steam games.
   * @returns A promise resolving to the Steam grid cache data.
   */
  static async getCacheData(steamApps: GameStruct[], shortcuts: GameStruct[]): Promise<{ [appid: string]: LibraryCacheEntry }> {
    const shortcutIds = Object.values(shortcuts).map((shortcut) => shortcut.appid.toString());
    const userId = get(activeUserId);
    const [ unfilteredCache, filteredCache, logoConfigPaths ] = await RustInterop.getCacheData(userId.toString(), shortcutIds, steamApps);

    // ? The user was switched while loading, the stores belong to someone else now.
    if (get(activeUserId) !== userId) return {};

    unfilteredLibraryCache.set(unfilteredCache);
    originalAppLibraryCache.set(structuredClone(filteredCache));
    appLibraryCache.set(filteredCache);

    await SteamController.cacheLogoConfigs(logoConfigPaths);

    return filteredCache;
  }

  /**
   * Gets the current user's steam games by reading the appinfo.vdf.
   * @returns A promise resolving to a list of steam games.
   * ? Logging complete.
   */
  private static async getGamesFromAppinfo(ids: string[], localConfigData: Record<string, LocalConfigEntry>): Promise<GameStruct[]> {
    // LogController.log("Loading games from appinfo.vdf...");
    const installedAppIds: string[] = await SteamController.getInstalledAppIds();

    const vdf: AppInfoVdf = await RustInterop.readAppinfoVdf();

    return vdf.entries
      .filter((entry) => !!entry && !!(entry.common))
      .filter((entry: any) => ids.includes(entry.appid.toString()))
      .map((entry) => {
        const commonData = entry.common!;
        const libraryAssets = commonData.library_assets_full;

        const localData = localConfigData[entry.appid]
        
        return {
          appid: entry.appid,
          name: commonData.name.toString().replace(/[®™©]/g, ""),
          gridInfo: {
            icon: commonData.icon ? (commonData.icon + ".jpg") : "",
            capsule: libraryAssets?.library_capsule?.image?.english ?? "",
            wideCapsule: libraryAssets?.library_header?.image?.english ?? commonData.header_image?.english ?? "",
            hero: libraryAssets?.library_hero?.image?.english ?? "",
            logo: libraryAssets?.library_logo?.image?.english ?? "",
          },
          type: commonData.type ?? "Game",
          installed: installedAppIds.includes(entry.appid.toString()),
          lastPlayed: localData?.lastPlayed ? parseInt(localData.lastPlayed) : undefined,
          playtime: localData?.playtime ? parseInt(localData.playtime) : undefined,
        };
      }).sort((gameA: GameStruct, gameB: GameStruct) => gameA.name.localeCompare(gameB.name));
  }

  /**
   * Gets the current user's steam games from the Steam Web API.
   * @param bUserId The u64 id of the current user.
   * @returns A promise resolving to a list of steam games.
   * ? Logging complete.
   */
  private static async getGamesFromSteamAPI(bUserId: bigint): Promise<string[]> {
    const requestTimeout = get(requestTimeoutLength);
    const res = await fetch(`https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/?key=${get(steamKey)}&steamid=${bUserId}&format=json&include_appinfo=true&include_played_free_games=true`, {
      method: "GET",
      signal: AbortSignal.timeout(requestTimeout)
    });

    if (res.ok) {
      return ((await res.json()).response?.games ?? []).map((game: any) => game.appid.toString());
    } else {
      const err = SteamController.xmlParser.parse(await res.text());

      get(showErrorSnackbar)({ message: t("Check your Steam API Key") });
      LogController.warn(`Error loading games from the Steam API: Status ${res.status}. Message: ${JSON.stringify(err)}. User should check their Steam API Key.`);
      return [];
    }
  }

  /**
   * Gets the current user's steam games by reading the localconfig.vdf.
   * @returns A promise resolving to a list of steam games.
   * ? Logging complete.
   */
  private static async filterByLocalConfig(): Promise<Record<string, LocalConfigEntry>> {
    const userId = get(activeUserId);
    return await RustInterop.readLocalconfigVdf(userId.toString());
  }

  /**
   * Loads the user's Steam apps using the **File System**.
   * @returns The list of steam apps.
   * ? Logging complete.
   */
  private static async getSteamAppsFromSystem(online: boolean): Promise<GameStruct[]> {
    const needsSteamAPIKey = get(needsSteamKey);

    const userId = get(activeUserId);
    const bUserId = BigInt(userId) + 76561197960265728n;

    let ids: string[] = [];
    let usedSteamAPI = false;
    
    // * Try loading games from the Steam API
    if (online && !needsSteamAPIKey) {
      try {
        ids = await this.getGamesFromSteamAPI(bUserId);
      } catch (e: any) {
        LogController.warn(`Unable to reach the Steam API, using the localconfig.vdf instead. Error: ${e?.message ?? e}`);
      }
      
      if (ids.length > 0) {
        usedSteamAPI = true;
        LogController.log(`Loaded ${ids.length} games from Steam API.`);
      }
    }
    
    DialogController.showProgressModal(t("Fetching games"), t("Loading games listed on your localconfig.vdf..."));
    let localConfigData: Record<string, LocalConfigEntry>;
    try {
      localConfigData = await this.filterByLocalConfig();
    } finally {
      DialogController.hideProgressModal();
    }
    
    // * Try loading games from the file system
    if (ids.length === 0) {
      ids = Object.keys(localConfigData);
      
      if (ids.length > 0) {
        LogController.log(`Loaded ${ids.length} games from localconfig.vdf.`);
      }
    }
    
    const installedAppIds = await SteamController.getInstalledAppIds();

    // ? The user could have been switched while loading, cleaning must not use the ids of someone else.
    if (get(activeUserId) === userId) {
      this.knownSteamAppIds = [ ...new Set([ ...ids, ...installedAppIds, ...Object.keys(localConfigData) ]) ];
      this.usedSteamAPI = usedSteamAPI;
    }
    
    const games = await SteamController.getGamesFromAppinfo(ids, localConfigData);

    return games;
  }

  /**
   * Loads the user's Steam apps using the **Steam Client**.
   * @returns The list of steam apps.
   * ? Logging complete.
   */
  private static async getSteamAppsFromClient(): Promise<GameStruct[]> {
    const userId = get(activeUserId);
    DialogController.showProgressModal(t("Fetching Games"), t("Loading games from Steam Client..."));

    try {
      const apps = await CEFInjectionController.getApps();

      if (!Array.isArray(apps)) {
        LogController.warn(`Failed to load games using Steam Client Injection.`);
        return [];
      }
      LogController.log(`Loaded ${apps.length} games from Steam Client Injection.`);

      const filters = await CEFInjectionController.getFilterData();
      
      if (filters) {
        LogController.log(`Loaded filter data from Steam Client Injection.`);
        steamClientFilterData.set(filters);
      }

      const localConfigIds = Object.keys(await this.filterByLocalConfig());
      const installedAppIds = await SteamController.getInstalledAppIds();

      if (get(activeUserId) === userId) {
        this.knownSteamAppIds = [ ...new Set([ ...apps.map((app) => app.appid.toString()), ...installedAppIds, ...localConfigIds ]) ];
        this.knowsAllApps = apps.length > 0;
      }
      // ? Soundtracks can have artwork, but they aren't shown.
      return apps.filter((app) => app.type !== "Soundtrack");
    } catch (e: any) {
      LogController.warn(`Failed to load games using Steam Client Injection. Error: ${e?.message ?? e}`);
      return [];
    } finally {
      DialogController.hideProgressModal();
    }
  }

  /**
   * Loads the user's Steam apps.
   * @returns The list of steam apps.
   * ? Logging complete.
   */
  static async getSteamApps(): Promise<GameStruct[]> {
    const online = get(isOnline);
    const useSteamClient = get(useCEFInjection);
    let games: GameStruct[] = []

    // ? The Steam client only knows the games of the user that is logged in.
    const users = Object.values(get(steamUsers));
    const loggedInUser = users.find((user) => user.MostRecent === "1") ?? users[0];
    const isLoggedIn = loggedInUser?.id32 === get(activeUserId).toString();

    if (online && useSteamClient && isLoggedIn) {
      games = await SteamController.getSteamAppsFromClient();
    }
    
    if (games.length === 0) {
      games = await SteamController.getSteamAppsFromSystem(online);
    }

    return games;
  }

  /**
   * Shows the provided shortcuts. Discards unsaved changes of their icons.
   * @param shortcuts The content of the shortcuts.vdf.
   * @returns The list of non steam games.
   */
  static setShortcuts(shortcuts: SteamShortcut[]): GameStruct[] {
    originalSteamShortcuts.set(structuredClone(shortcuts));
    steamShortcuts.set(shortcuts);

    const games = shortcuts.map((shortcut: any) => {
      return {
        appid: shortcut.appid,
        name: SteamController.getShortcutName(shortcut),
        type: "Game",
        installed: true,
        lastPlayed: shortcut.LastPlayTime ?? undefined,
      };
    });
    nonSteamGames.set(games);

    return games;
  }

  /**
   * Gets the user's apps.
   * ? Logging complete.
   */
  static async getUserApps(): Promise<void> {
    const userId = get(activeUserId);
    this.knownSteamAppIds = [];
    this.knowsAllApps = false;
    this.usedSteamAPI = false;

    const libraryCacheDir = await RustInterop.getLibraryCacheDirectory();
    if (libraryCacheDir.startsWith("DNE")) {
      await DialogController.message("LibraryCache Did Not Exist!", "ERROR", t("SARM was unable to read your librarycache folder. The path {0} did not exist. Please open Steam and go to the library tab so it caches a few game grids.", libraryCacheDir.substring(3)), t("Ok"));
      await exit(0);
    }

    const [ shortcuts, steamApps ] = await Promise.all([
      RustInterop.readShortcutsVdf(userId.toString()),
      SteamController.getSteamApps(),
    ]);

    // ? The user was switched while loading.
    if (get(activeUserId) !== userId) return;

    this.loadedApps = steamApps;
    const structuredShortcuts = SteamController.setShortcuts(Object.values(shortcuts));

    const filteredCache = await SteamController.getCacheData(steamApps, structuredShortcuts);
    if (get(activeUserId) !== userId) return;
    const filteredKeys = Object.keys(filteredCache);
      

    // * Set the global state with the loaded values.
    const games = steamApps.filter((entry: GameStruct) => filteredKeys.includes(entry.appid.toString()));
    steamGames.set(games);

    if (games.length === 0 && structuredShortcuts.length === 0) {
      get(showErrorSnackbar)({ message: t("Failed to load games") });
    }
  }
}