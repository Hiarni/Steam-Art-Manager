import { t } from "@i18n";
import { DialogController, LogController, RustInterop } from "@controllers";
import { canSave, steamInstallPath } from "@stores/AppState";
import { showSteamPathModal, steamPathModalClose } from "@stores/Modals";
import { GridTypes } from "@types";
import { convertFileSrc } from "@tauri-apps/api/core";
import { exit, relaunch } from "@tauri-apps/plugin-process";
import { get } from "svelte/store";

/**
 * Debounces a function by the provided interval.
 * @param func The function to debounce.
 * @param wait How long to wait before running the function after the last call.
 * @param immediate Whether to run the function immediately, then debounce, or debounce from the start.
 * @returns The debounced function.
 */
export function debounce(func: any, wait:number, immediate?: boolean) {
  let timeout:any|null;

  return function (...args: any[]) {
    const later = function () {
      timeout = null;
      if (!immediate) func(...args);
    };

    const callNow = immediate && !timeout;
    clearTimeout(timeout as any);
    timeout = setTimeout(later, wait);
    
    if (callNow) func(...args);
  }
}

/**
 * Throttles a function to only run every provided interval. From underscore souce code.
 * @param func The function to throttle.
 * @param wait How long to wait before running the function again.
 * @param immediate Whether to run the function immediately or not. 
 * @returns The throttled function.
 */
export function throttle(func: any, wait: number, immediate = false) {
  let context: any, args: any, result: any;
  let timeout: any = null;
  let previous: any = 0;

  const later = function() {
    previous = immediate === false ? 0 : new Date();
    timeout = null;
    result = func.apply(context, args);
    if (!timeout) context = args = null;
  };

  return function() {
    const now = new Date();
    if (!previous && immediate === false) previous = now;
    // @ts-ignore
    const remaining = wait - (now - previous);
    // @ts-ignore
    context = this;
    args = arguments;

    if (remaining <= 0 || remaining > wait) {
      if (timeout) {
        clearTimeout(timeout);
        timeout = null;
      }

      previous = now;
      result = func.apply(context, args);

      if (!timeout) context = args = null;
    } else if (!timeout && immediate !== false) {
      timeout = setTimeout(later, remaining);
    }

    return result;
  }
}

/**
 * Prevents a keyboard event from running unless the key is the provided key
 * @param key The key to listen for.
 * @param listener The listener to call.
 * @returns A function to run when a key is pressed.
 */
export function onlyOnKey(key: string, listener: (e?: KeyboardEvent) => void): (e: KeyboardEvent) => void {
  return (e: KeyboardEvent) => {
    if (e.key === key) {
      listener(e);
    }
  }
}

/**
 * Handles showing the Steam install path selection dialog.
 */
export async function steamDialogSequence(): Promise<void> {
  // * We need to use the async here because we resolve the promise in a modal callback.
  // eslint-disable-next-line no-async-promise-executor
  return new Promise<void>(async (resolve) => {
    const hasSteamInstalled = await DialogController.ask("Steam Not Found", "WARNING", t("SARM could not locate Steam. Do you have it installed?"), t("Yes"), t("No"));

    if (hasSteamInstalled) {
      showSteamPathModal.set(true);
      steamPathModalClose.set(async () => {
        showSteamPathModal.set(false);
        resolve();
      });
    } else {
      await DialogController.message("SARM Could Not Initialize", "ERROR", t("Please install Steam and login once, then restart SARM."), t("Ok"));
      await exit(0);
      resolve();
    }
  });
}

/**
 * Handles determining the Steam installation path.
 * @param savedInstallPath The current saved install path.
 */
export async function findSteamPath(savedInstallPath: string): Promise<void> {
  if (savedInstallPath !== "") {
    const isValidInstall = await validateSteamPath(savedInstallPath);

    if (isValidInstall) {
      steamInstallPath.set(savedInstallPath);
    } else {
      await steamDialogSequence();
    }
  } else {
    const returnedInstallPath = await RustInterop.addSteamToScope();

    if (returnedInstallPath === "") {
      await DialogController.message("Unrecoverable Error", "ERROR", t("A Steam installation was found but could not be added to scope. Please restart, and if the problem persists, open an issue on SARM's GitHub repository."), t("Ok"));
      await exit(0);
    } else if (returnedInstallPath === "DNE") {
      await steamDialogSequence();
    } else {
      steamInstallPath.set(returnedInstallPath);
    }
  }
}

/**
 * Reloads the app.
 * @param saveChanges The function to run if changes should be saved.
 */
export async function restartApp(saveChanges?: () => Promise<boolean>, messageOnNoChanges = false): Promise<void> {
  const canSaveChanges = get(canSave)
  
  if (canSaveChanges && saveChanges) {
    const shouldSave = await DialogController.ask("Warning!", "WARNING", t("You have unsaved changes, do you want to save? All changes will be lost if you do not."), t("Save"), t("Don't Save"));
    
    if (shouldSave && !(await saveChanges())) return;
  } else if (messageOnNoChanges) {
    await DialogController.message("Restart Needed", "INFO", t("Steam Art Manager will now restart."), t("Ok"));
  }
  
  LogController.log("Reloading...");
  await relaunch();
}

/**
 * Checks if the provided path is a valid Steam installation.
 * @param path The path to check.
 * @returns True if the path is a valid install.
 */
export async function validateSteamPath(steamPath: string): Promise<boolean> {
  return await RustInterop.validateSteamPath(steamPath);
}


// /**
//  * Checks if the provided Steam api key is valid for the current user.
//  * @param key The api key to test.
//  * @param userId Optional property to specify the userId used to test.
//  * @returns A promise resolving to true if the key is valid, false if not.
//  */
// export async function validateSteamAPIKey(key: string, userId?: number): Promise<boolean> {
//   const bUserId = BigInt(userId ?? get(activeUserId)) + 76561197960265728n;
//   const timeout = get(requestTimeoutLength)

//   const res = await fetch(`http://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/?key=${key}&steamid=${bUserId}&format=json&include_appinfo=true&include_played_free_games=true`, {
//     method: "GET",
//     signal: AbortSignal.timeout(timeout)
//   });

//   return res.ok;
// }

// /**
//  * Checks if the provided SteamGridDB api key is valid.
//  * @param key The api key to test.
//  * @returns A promise resolving to true if the key is valid, false if not.
//  */
// export async function validateSGDBAPIKey(key: string): Promise<boolean> {
//   if (key === "") return false;
  
//   const apiModel = new SGDB(key);

//   try {
//     const res = await apiModel.searchGame("s");
//     return res?.length > 0;
//   } catch (e: any) {
//     console.error(e);
//     return false;
//   }
// }

/**
 * Gets the plural of a grid type in English.
 * @param gridType The type of grid.
 */
export function gridTypePlural(gridType: GridTypes): string {
  return gridType === GridTypes.HERO ? "Heroes" : `${gridType}s`;
}

let imagesVersion = 0;
let allImagesVersion = 0;
const changedImages = new Map<string, number>();

/**
 * Makes sure that changed images are loaded again. Otherwise the webview shows the old image, since the path is the same.
 * @param paths The changed images. Leave out if any image could have changed.
 */
export function markImagesChanged(paths?: string[]): void {
  imagesVersion++;

  if (paths) {
    for (const path of paths) changedImages.set(path, imagesVersion);
  } else {
    changedImages.clear();
    allImagesVersion = imagesVersion;
  }
}

/**
 * Gets the URL of a local image.
 * @param path The path of the image.
 */
export function getImageUrl(path: string): string {
  const version = changedImages.get(path) ?? allImagesVersion;
  return version === 0 ? convertFileSrc(path) : `${convertFileSrc(path)}?v=${version}`;
}
