import { language, t } from "@i18n";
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
import { CEFInjectionController } from "@controllers";
import { DEFAULT_SETTINGS } from "@models";
import { activeUserId, appTypes, autoGenLogoPos, cacheSelectedGrids, canSave, customGameNames, dbFilters, debugMode, filterGridsBy, gamesSize, gridImageSize, gridsSize, gridType, hiddenGameIds, loadingSettings, needsSGDBAPIKey, needsSteamKey, onlyShowInstalled, onlyShowMissing, optionsSize, previewGridsOnClick, renderGamesInList, savedManualGames, selectedCleanGridsPreset, selectedManualGamesAddMethod, showCachedGrids, showErrorSnackbar, showHidden, showInfoSnackbar, sortGridsBy, steamGridDBKey, steamInstallPath, steamKey, steamUsers, theme, useCEFInjection, userSelectedGrids } from "@stores/AppState";
import { path } from "@tauri-apps/api";
import * as fs from "@tauri-apps/plugin-fs";
import { exit } from "@tauri-apps/plugin-process";
import type { GridTypes, Settings, SteamUser } from "@types";
import { findSteamPath, restartApp } from "@utils";
import { get, type Unsubscriber } from "svelte/store";
import { DialogController } from "./DialogController";
import { LogController } from "./LogController";
import { RustInterop } from "./RustInterop";

/**
 * The main controller for the application.
 */
export class SettingsController {
  static settingsPath = "";
  private static settings: Settings;
  private static subscriptions: Unsubscriber[] = [];
  private static oldValues: Record<string, any> = {};
  private static pendingWrite: Promise<void> = Promise.resolve();
  private static hasWriteFailed = false;

  /**
   * Settings whose keys are created by the user. They must never be compared to the defaults.
   */
  private static readonly USER_KEYED_SETTINGS = [ "steamApiKeyMap", "customGameNames", "userSelectedGrids" ];

  /**
   * Initializes the SettingsController.
   */
  static async init() {
    loadingSettings.set(true);
    await SettingsController.setSettingsPath();
    SettingsController.settings = await SettingsController.loadSettingsFromSystem();

    LogController.log("Finished loading settings.");

    await SettingsController.setStores();
    loadingSettings.set(false);

    SettingsController.registerSubs();
  }

  /**
   * Sets `settingsPath` and copies default settings if necessary.
   */
  private static async setSettingsPath(): Promise<void> {
    const appDir = await path.appConfigDir();
    if (!(await fs.exists(appDir))) await fs.mkdir(appDir);

    const setsPath = await path.join(appDir, "settings.json");
    SettingsController.settingsPath = setsPath;
  }

  /**
   * Writes the settings one after another. The current file is only replaced once the new one is complete.
   */
  private static writeSettings(settings: Settings): Promise<void> {
    const write = async () => {
      const tempPath = `${SettingsController.settingsPath}.tmp`;
      const contents = JSON.stringify(settings);

      // ? Other programs might lock the file for a moment.
      for (let attempt = 1; ; attempt++) {
        try {
          await fs.writeTextFile(tempPath, contents);
          await fs.rename(tempPath, SettingsController.settingsPath);
          SettingsController.hasWriteFailed = false;
          return;
        } catch (e: any) {
          if (attempt === 5) throw e;
          await new Promise((resolve) => setTimeout(resolve, 300));
        }
      }
    };

    SettingsController.pendingWrite = SettingsController.pendingWrite.then(write).catch((e: any) => {
      SettingsController.hasWriteFailed = true;
      get(showErrorSnackbar)({ message: t("Failed to save your settings!") });
      LogController.error(`Failed to write the settings. Error: ${e?.message ?? e}`);
    });
    return SettingsController.pendingWrite;
  }

  /**
   * Waits until all changed settings are written.
   * @returns Whether they were saved.
   */
  static async finishWriting(): Promise<boolean> {
    await SettingsController.pendingWrite;
    // ? The changed values count as written, so nothing else would try it again.
    if (SettingsController.hasWriteFailed) await SettingsController.writeSettings(SettingsController.settings);
    return !SettingsController.hasWriteFailed;
  }

  /**
   * Reads a file. Other programs might lock it for a moment.
   * The app is closed if it stays locked, since the defaults would replace the user's settings.
   */
  private static async readFile(filePath: string): Promise<string> {
    for (let attempt = 0; attempt < 5; attempt++) {
      try {
        return await fs.readTextFile(filePath);
      } catch (e: any) {
        LogController.warn(`Failed to read ${filePath}. Error: ${e?.message ?? e}`);
        // ? The file isn't locked, but contains something else than text.
        if (`${e?.message ?? e}`.includes("UTF-8")) return "";
        await new Promise((resolve) => setTimeout(resolve, 300));
      }
    }

    await DialogController.message("Can't Read Your Settings", "ERROR", t("Another program might be using {0}. Please close it and start Steam Art Manager again.", filePath), t("Ok"));
    await exit(0);
    return "";
  }

  /**
   * Copies a file. The app works without the copy, so errors are only logged.
   */
  private static async copyFile(sourcePath: string, destPath: string): Promise<void> {
    try {
      await fs.copyFile(sourcePath, destPath);
    } catch (e: any) {
      LogController.warn(`Failed to copy ${sourcePath} to ${destPath}. Error: ${e?.message ?? e}`);
    }
  }

  /**
   * Reads the settings. Falls back to the backup of the last start if the file is damaged.
   */
  private static async readSettings(): Promise<any> {
    const settingsPath = SettingsController.settingsPath;
    const backupPath = `${settingsPath}.bak`;

    for (const filePath of [ settingsPath, backupPath ]) {
      if (!(await fs.exists(filePath))) continue;

      let settings: any;
      const contents = await SettingsController.readFile(filePath);

      try {
        settings = JSON.parse(contents);
        if (typeof settings !== "object" || settings === null) throw new Error("Not an object");
      } catch (e: any) {
        LogController.error(`${filePath} is damaged. Error: ${e?.message ?? e}`);
        if (filePath === settingsPath) await SettingsController.copyFile(settingsPath, `${settingsPath}.damaged`);
        continue;
      }

      if (filePath === settingsPath) await SettingsController.copyFile(settingsPath, backupPath);
      return settings;
    }

    return {};
  }

  /**
   * Migrate the settings structure to account for changes in the structure.
   */
  private static migrateSettingsStructure(oldSettings: any): any {
    oldSettings.windowSettings ??= {};
    oldSettings.windowSettings.main ??= {};

    // ? Older versions saved this as a boolean.
    if (typeof oldSettings.windowSettings.main.gameViewType === "boolean") {
      oldSettings.windowSettings.main.gameViewType = Number(oldSettings.windowSettings.main.gameViewType);
    }

    if (oldSettings?.filters) {
      oldSettings.windowSettings.main.filters = oldSettings.filters ?? DEFAULT_SETTINGS.windowSettings.main.filters;
      delete oldSettings.filters;
    }

    if (oldSettings?.panels) {
      oldSettings.windowSettings.main.panels = oldSettings.panels ?? DEFAULT_SETTINGS.windowSettings.main.panels;
      delete oldSettings.panels;
    }

    if (oldSettings?.gameViewType) {
      oldSettings.windowSettings.main.gameViewType = oldSettings.gameViewType ?? DEFAULT_SETTINGS.windowSettings.main.gameViewType;
      delete oldSettings.gameViewType;
    }

    return oldSettings;
  }

  /**
   * Gets the settings data and updates it if needed.
   */
  private static async loadSettingsFromSystem(): Promise<Settings> {
    // ? Has to happen first, fields that aren't part of the defaults get deleted below.
    let settings: Settings = SettingsController.migrateSettingsStructure(await SettingsController.readSettings());
    
    const defaultSettings = structuredClone(DEFAULT_SETTINGS);

    const recursivelySetNew = (defaults: any, current: any) => {
      const curKeys = Object.keys(current);
      const defEntries = Object.entries(defaults);

      for (const [ key, val ] of defEntries) {
        if (!curKeys.includes(key) || current[key] === null || typeof current[key] !== typeof val) {
          current[key] = val;
        } else if (typeof val === "object" && !Array.isArray(val)) {
          current[key] = recursivelySetNew(val, current[key]);
        }
      }

      return current
    }

    settings = recursivelySetNew(defaultSettings, settings);

    const recursivelyDeleteOld = (defaults: any, current: any) => {
      const defKeys = Object.keys(defaults);

      for (const key in current) {
        if (!defKeys.includes(key)) {
          delete current[key];
        } else if (typeof current[key] === "object" && !Array.isArray(current[key]) && !SettingsController.USER_KEYED_SETTINGS.includes(key)) {
          current[key] = recursivelyDeleteOld(defaults[key], current[key])
        }
      }
      
      return current
    }

    settings = recursivelyDeleteOld(defaultSettings, settings);
    
    settings.version = APP_VERSION;

    await SettingsController.writeSettings(settings);

    LogController.log("Finished checking settings for new app version and/or migration.");

    return settings;
  }


  /**
   * Gets the default value for the given settings field.
   * @param field The settings property to get.
   * @returns The default value for the field.
   */
  static getDefault<T>(field: string): T {
    const settings = structuredClone(DEFAULT_SETTINGS);
    const fieldPath = field.split(".");
    let parentObject = settings;

    for (let i = 0; i < fieldPath. length - 1; i++) {
      // @ts-expect-error This will always be fine.
      parentObject = parentObject[fieldPath[i]];
    }

    // @ts-expect-error This will always be fine.
    return parentObject[fieldPath[fieldPath.length - 1]];
  }

  /**
   * Gets a setting.
   * @param field The key of the setting to get.
   */
  static get<T>(field: string): T {
    const settings = structuredClone(SettingsController.settings);
    const fieldPath = field.split(".");
    let parentObject = settings;

    for (let i = 0; i < fieldPath. length - 1; i++) {
      const key = fieldPath[i];
      
      if (Object.keys(parentObject).includes(key)) {
        // @ts-expect-error This will always be fine.
        parentObject = parentObject[key];
      } else {
        const defaultValue = SettingsController.getDefault<T>(field);
        LogController.log(`Field ${field} didn't exist. Returning default value ${defaultValue}.`);
        return defaultValue;
      }
    }

    const finalKey = fieldPath[fieldPath.length - 1];
    if (Object.keys(parentObject).includes(finalKey)) {
      // @ts-expect-error This will always be fine.
      return parentObject[finalKey];
    } else {
      const defaultValue = SettingsController.getDefault<T>(field);
      LogController.log(`Field ${field} didn't exist. Returning default value ${defaultValue}.`);
      return defaultValue;
    }
  }

  /**
   * Sets a setting's value.
   * @param key The key of the setting to set.
   * @param value The setting's value
   */
  static async set<T>(key: string, value: T) {
    await SettingsController.setOnChange(key)(value);
  }

  private static setOnChange<T>(key: string): (value: T) => Promise<void> {
    const keys = key.split(".");
    const lastKey = keys[keys.length - 1];

    let parentObject = SettingsController.settings as any;
    for (let i = 0; i < keys.length - 1; i++) {
      parentObject = parentObject[keys[i]];
    }

    return async (value: T) => {
      if (JSON.stringify(SettingsController.oldValues[key]) !== JSON.stringify(value)) {
        parentObject[lastKey] = value;
        if (typeof value === "object") {
          SettingsController.oldValues[key] = structuredClone(value);
        } else {
          SettingsController.oldValues[key] = value;
        }
        
        await SettingsController.writeSettings(SettingsController.settings);
        
        // ? API keys must not end up in the log, users share it when reporting issues.
        LogController.log(key.toLowerCase().includes("apikey") ? `Updated setting ${key}.` : `Updated setting ${key} to ${JSON.stringify(value)}.`);
      }
    }
  }

  /**
   * Loads the settings associated with the current Steam user.
   * @returns The userId of the active user.
   */
  private static async loadUserSettings(): Promise<string> {
    const users = await RustInterop.getSteamUsers();
    const cleanedUsers: { [id: string]: SteamUser } = {};

    if (Object.keys(users).length === 0) {
      await DialogController.message(
        "No Steam Users Found",
        "ERROR",
        t("No Steam users were found while reading the loginusers file. Typically this is because you have not logged in to Steam yet. Please log in at least once, then restart SARM."),
        t("Ok"),
      );
      LogController.error("Expected to find at least 1 Steam user but found 0.");
      await exit(0);
    }

    // ? need to clean the data here bc props can vary in terms of case
    for (const [ id, user ] of Object.entries(users)) {
      const userKeys = Object.keys(user);
      const lowerCaseUser = Object.fromEntries(
        userKeys
          .filter((key: string) => !!key)
          // @ts-expect-error since we're mapping from user's keys, it should always work.
          .map((key: string) => [ key.toLowerCase(), user[key] ])
      );

      if (!lowerCaseUser.id64 || !lowerCaseUser.id32) {
          continue;
      }

      cleanedUsers[id] = {
        id64: lowerCaseUser.id64,
        id32: lowerCaseUser.id32,
        AccountName: lowerCaseUser.accountname ?? 'Unkown',
        PersonaName: lowerCaseUser.personaname ?? 'Unkown',
        MostRecent: lowerCaseUser.mostrecent ?? "0",
      }
    }

    steamUsers.set(cleanedUsers);

    const usersList = Object.values(cleanedUsers);
    const savedUserId = SettingsController.settings.steamUserId;
    SettingsController.oldValues["steamUserId"] = savedUserId;
    // ? The saved user might have been removed from Steam.
    const activeUser = usersList.find((user) => user.id32 === savedUserId) ?? usersList.find((user) => user.MostRecent === "1") ?? usersList[0];
    activeUserId.set(parseInt(activeUser.id32));

    return activeUser.id32;
  }

  private static async setStores(): Promise<void> {
    const languageSetting = SettingsController.settings.language;
    SettingsController.oldValues["language"] = languageSetting;
    language.set(languageSetting);

    const themeSetting = SettingsController.settings.theme;
    SettingsController.oldValues["theme"] = themeSetting;
    theme.set(themeSetting);
    document.body.setAttribute("data-theme", themeSetting === 0 ? "dark" : themeSetting === 1 ? "light" : "auto");

    const debugModeSetting = SettingsController.settings.debugMode;
    SettingsController.oldValues["debugMode"] = debugModeSetting;
    debugMode.set(debugModeSetting);
    if (debugModeSetting) await RustInterop.toggleDevTools(true);

    const appTypesSetting = SettingsController.settings.appTypes;
    SettingsController.oldValues["appTypes"] = structuredClone(appTypesSetting);
    appTypes.set(appTypesSetting);

    const steamInstallPathSetting = SettingsController.settings.steamInstallPath;
    await findSteamPath(steamInstallPathSetting);
    
    // ! Has to load after the steam install path.
    const useCEFInjectionSetting = SettingsController.settings.useCEFInjection;
    SettingsController.oldValues["useCEFInjection"] = useCEFInjectionSetting;
    useCEFInjection.set(useCEFInjectionSetting);
    if (useCEFInjectionSetting) {
      await CEFInjectionController.startCEFInjection(false);
    }

    const activeUserId = await SettingsController.loadUserSettings();
    if (activeUserId === "0") {
      get(showInfoSnackbar)({ message: t("User id was 0, try opening steam then restart the SARM") });
      LogController.error("User id was 0, try opening steam then restart the SARM");
    } else {
      const sgdbKeySetting = SettingsController.settings.steamGridDbApiKey;
      SettingsController.oldValues["steamGridDbApiKey"] = sgdbKeySetting;
      
      if (sgdbKeySetting !== "") {
        steamGridDBKey.set(sgdbKeySetting);
        needsSGDBAPIKey.set(false);
      }
  
      const steamApiKeyMapSetting = SettingsController.settings.steamApiKeyMap;
      SettingsController.oldValues["steamApiKeyMap"] = structuredClone(steamApiKeyMapSetting);
      if (steamApiKeyMapSetting[activeUserId] && steamApiKeyMapSetting[activeUserId] !== "") {
        steamKey.set(steamApiKeyMapSetting[activeUserId]);
        needsSteamKey.set(false);
      }

      
      let manualSteamGamesSetting = SettingsController.settings.manualSteamGames;
      manualSteamGamesSetting = manualSteamGamesSetting.map((game) => ({
        ...game,
        // ? Older versions saved ids that were entered by hand as text.
        appid: Number(game.appid),
        type: game.type ?? "Game"
      }))
      SettingsController.oldValues["manualSteamGames"] = structuredClone(manualSteamGamesSetting);
      if (manualSteamGamesSetting.length > 0) {
        savedManualGames.set(manualSteamGamesSetting);
        LogController.log(`Loaded ${manualSteamGamesSetting.length} manually added games.`);
      }
  
      const customGameNamesSetting = SettingsController.settings.customGameNames;
      SettingsController.oldValues["customGameNames"] = structuredClone(customGameNamesSetting);
      customGameNames.set(customGameNamesSetting);
      LogController.log(`Loaded ${Object.keys(customGameNamesSetting).length} custom game names.`);
  
      const hiddenGameIdsSetting = SettingsController.settings.hiddenGameIds;
      SettingsController.oldValues["hiddenGameIds"] = structuredClone(hiddenGameIdsSetting);
      hiddenGameIds.set(hiddenGameIdsSetting);
  
      const cacheSelectedGridsSetting = SettingsController.settings.cacheSelectedGrids;
      SettingsController.oldValues["cacheSelectedGrids"] = cacheSelectedGridsSetting;
      cacheSelectedGrids.set(cacheSelectedGridsSetting);
  
      const userSelectedGridsSetting = SettingsController.settings.userSelectedGrids;
      SettingsController.oldValues["userSelectedGrids"] = structuredClone(userSelectedGridsSetting);
      userSelectedGrids.set(userSelectedGridsSetting);

  
      const showHiddenGamesSetting = SettingsController.settings.showHiddenGames;
      SettingsController.oldValues["showHiddenGames"] = showHiddenGamesSetting;
      showHidden.set(showHiddenGamesSetting);
  
      const onlyShowMissingSetting = SettingsController.settings.onlyShowMissing;
      SettingsController.oldValues["onlyShowMissing"] = onlyShowMissingSetting;
      onlyShowMissing.set(onlyShowMissingSetting);
  
      const onlyShowInstalledSetting = SettingsController.settings.onlyShowInstalled;
      SettingsController.oldValues["onlyShowInstalled"] = onlyShowInstalledSetting;
      onlyShowInstalled.set(onlyShowInstalledSetting);
  
      const previewGridsOnClickSetting = SettingsController.settings.previewOnClick;
      SettingsController.oldValues["previewOnClick"] = previewGridsOnClickSetting;
      previewGridsOnClick.set(previewGridsOnClickSetting);

      
      const dbFiltersSetting = SettingsController.settings.windowSettings.main.filters;
      SettingsController.oldValues["windowSettings.main.filters"] = structuredClone(dbFiltersSetting);
      dbFilters.set(dbFiltersSetting);
      
      const gridTypeSetting = SettingsController.settings.windowSettings.main.type as GridTypes;
      SettingsController.oldValues["windowSettings.main.type"] = gridTypeSetting;
      gridType.set(gridTypeSetting);
      
      const showCachedSetting = SettingsController.settings.windowSettings.main.showCached;
      SettingsController.oldValues["windowSettings.main.showCached"] = showCachedSetting;
      showCachedGrids.set(showCachedSetting);
      
      const gameViewTypeSetting = SettingsController.settings.windowSettings.main.gameViewType;
      SettingsController.oldValues["windowSettings.main.gameViewType"] = gameViewTypeSetting;
      renderGamesInList.set(gameViewTypeSetting === 1);

      const gridImageSizeSetting = SettingsController.settings.windowSettings.main.gridImageSize;
      SettingsController.oldValues["windowSettings.main.gridImageSize"] = gridImageSizeSetting;
      gridImageSize.set(gridImageSizeSetting);
      
      const sortGridsBySetting = SettingsController.settings.windowSettings.main.sortBy;
      SettingsController.oldValues["windowSettings.main.sortBy"] = sortGridsBySetting;
      sortGridsBy.set(sortGridsBySetting);
      
      const filterGridsBySetting = SettingsController.settings.windowSettings.main.filterBy;
      SettingsController.oldValues["windowSettings.main.filterBy"] = filterGridsBySetting;
      filterGridsBy.set(filterGridsBySetting);
  
      
      const panelSizeSetting = SettingsController.settings.windowSettings.main.panels;
      SettingsController.oldValues["windowSettings.main.panels"] = structuredClone(panelSizeSetting);
      optionsSize.set(panelSizeSetting.options);
      gamesSize.set(panelSizeSetting.games);
      gridsSize.set(panelSizeSetting.grids);
  
  
      const cleanGridsPresetSetting = SettingsController.settings.windowSettings.cleanGrids.preset;
      SettingsController.oldValues["windowSettings.cleanGrids.preset"] = cleanGridsPresetSetting;
      selectedCleanGridsPreset.set(cleanGridsPresetSetting);
  
      const manageManualGamesMethodSetting = SettingsController.settings.windowSettings.manageManualGames.method;
      SettingsController.oldValues["windowSettings.manageManualGames.method"] = manageManualGamesMethodSetting;
      selectedManualGamesAddMethod.set(manageManualGamesMethodSetting);
      
      
      const fixesSetting = SettingsController.settings.fixes;
      const autoGenLogoPosSetting = fixesSetting.autoGenLogoPos;
      SettingsController.oldValues["fixes.autoGenLogoPos"] = autoGenLogoPosSetting;
      autoGenLogoPos.set(autoGenLogoPosSetting);

      
      LogController.log("Finished loading app settings.");
      loadingSettings.set(false);
    }
  }

  /**
   * Registers the store listeners responsible for automatically updating the settings.
   */
  static registerSubs() {
    let activePath = SettingsController.oldValues["steamInstallPath"];

    SettingsController.subscriptions = [
      steamInstallPath.subscribe(async (newPath) => {
        if (newPath !== activePath) {
          const oldPath = activePath;
          activePath = newPath;
          SettingsController.set("steamInstallPath", newPath);
  
          if (oldPath) {
            const shouldReloadGames = await DialogController.ask(
              "Steam Install Path Changed",
              "WARNING",
              t("A change to your Steam install path was detected, would you like to reload your games?") + (get(canSave) ? ` ${t("Your unsaved changes will be lost.")}` : ""),
              t("Yes"),
              t("No")
            );
  
            if (shouldReloadGames) {
              await restartApp();
            } else {
              // ? The loaded games belong to the old path, the new one is used after the next start.
              activePath = oldPath;
              steamInstallPath.set(oldPath);
            }
          }
        }
      }),
      // * See src/components/modals/settings/SettingsModal.svelte for `sgdbApiKey` and `steamApiKeyMap` handling.
      hiddenGameIds.subscribe(SettingsController.setOnChange("hiddenGameIds")),
      savedManualGames.subscribe(SettingsController.setOnChange("manualSteamGames")),
      customGameNames.subscribe(SettingsController.setOnChange("customGameNames")),
  
      theme.subscribe(SettingsController.setOnChange("theme")),
      language.subscribe(SettingsController.setOnChange("language")),
      debugMode.subscribe(SettingsController.setOnChange("debugMode")),
      useCEFInjection.subscribe(SettingsController.setOnChange("useCEFInjection")),
      appTypes.subscribe(SettingsController.setOnChange("appTypes")),
      showHidden.subscribe(SettingsController.setOnChange("showHiddenGames")),
      onlyShowInstalled.subscribe(SettingsController.setOnChange("onlyShowInstalled")),
      onlyShowMissing.subscribe(SettingsController.setOnChange("onlyShowMissing")),
      previewGridsOnClick.subscribe(SettingsController.setOnChange("previewOnClick")),
      cacheSelectedGrids.subscribe(SettingsController.setOnChange("cacheSelectedGrids")),
      userSelectedGrids.subscribe(SettingsController.setOnChange("userSelectedGrids")),
  
      dbFilters.subscribe(SettingsController.setOnChange("windowSettings.main.filters")),
      sortGridsBy.subscribe(SettingsController.setOnChange("windowSettings.main.sortBy")),
      filterGridsBy.subscribe(SettingsController.setOnChange("windowSettings.main.filterBy")),
  
      // * See src/windows/Main.svelte for `windowSettings.main.panels` handling.
      renderGamesInList.subscribe((renderInList) => SettingsController.set("windowSettings.main.gameViewType", Number(renderInList))),
      gridImageSize.subscribe(SettingsController.setOnChange("windowSettings.main.gridImageSize")),
      gridType.subscribe(SettingsController.setOnChange("windowSettings.main.type")),
      showCachedGrids.subscribe(SettingsController.setOnChange("windowSettings.main.showCached")),
  
      selectedManualGamesAddMethod.subscribe(SettingsController.setOnChange("windowSettings.manageManualGames.method")),
      selectedCleanGridsPreset.subscribe(SettingsController.setOnChange("windowSettings.cleanGrids.preset")),
      
      autoGenLogoPos.subscribe(SettingsController.setOnChange("fixes.autoGenLogoPos")),
    ];


  }

  /**
   * Handles destroying the settings.
   */
  static destroy() {
    for (const unsub of SettingsController.subscriptions) {
      unsub();
    }
  }
}