<script lang="ts">
  import { language, t, type Language } from "@i18n";
  import {
    AppController,
    CEFInjectionController,
    DialogController,
    LogController,
    RustInterop,
    SettingsController,
  } from "@controllers";
  import { isOverflowing } from "@directives";
  import { Folder } from "@icons";
  import { Button, IconButton } from "@interactables";
  import { APP_TYPES } from "@models";
  import {
    activeUserId,
    appTypes,
    autoGenLogoPos,
    cacheSelectedGrids,
    canSave as hasUnsavedGrids,
    debugMode,
    filterGridsBy,
    loadingGames,
    needsSGDBAPIKey,
    needsSteamKey,
    previewGridsOnClick,
    showInfoSnackbar,
    sortGridsBy,
    steamGridDBKey,
    steamInstallPath,
    steamKey,
    steamUsers,
    useCEFInjection,
  } from "@stores/AppState";
  import { showSettingsModal } from "@stores/Modals";
  import { FilterMethods, SortMethods } from "@types";
  import { validateSteamPath } from "@utils";
  import { onDestroy, onMount } from "svelte";
  import type { Unsubscriber } from "svelte/store";
  import ModalBody from "../modal-utils/ModalBody.svelte";
  import ChecklistArrayEntry from "./ChecklistArrayEntry.svelte";
  import DropdownEntry from "./DropdownEntry.svelte";
  import FilePathEntry from "./FilePathEntry.svelte";
  import TextFieldEntry from "./TextFieldEntry.svelte";
  import ToggleFieldEntry from "./ToggleFieldEntry.svelte";

  let activeUserIdUnsub: Unsubscriber;
  let usersUnsub: Unsubscriber;

  let open = $state(true);
  let overflowing = $state(false);
  let steamApiKeyChanged = false;

  /**
   * The function to run when the modal closes.
   */
  function onClose() {
    $showSettingsModal = false;

    if (steamApiKeyChanged) {
      DialogController.ask(
        "Steam API Key Changed",
        "WARNING",
        t("Your Steam API key has been changed, would you like to reload your games?") +
          ($hasUnsavedGrids
            ? ` ${t("Your unsaved changes will be lost.")}`
            : ""),
        t("Yes"),
        t("No"),
      ).then((confirmed: boolean) => {
        if (confirmed) {
          $loadingGames = true;
          AppController.reloadSteamGames();
        }
      });
    }
  }

  let hasChanges = $state(false);
  let invalidFields = $state({
    steamInstallLocation: false,
    steamGridKey: false,
    steamAPIKey: false,
  });
  let canSave = $derived(
    hasChanges && !Object.values(invalidFields).includes(true),
  );

  let users = $derived(
    Object.values($steamUsers).map((user) => {
      return {
        label: user.PersonaName,
        data: user.id32,
      };
    }),
  );
  let selectedUserId = $derived($activeUserId.toString());

  let steamGridKey = $state($steamGridDBKey);
  let steamAPIKey = $state($steamKey);
  // ? Differs from the store if a new path was saved without reloading.
  const getSavedInstallPath = () =>
    SettingsController.get<string>("steamInstallPath") || $steamInstallPath;
  let steamInstallLocation = $state(getSavedInstallPath());
  let useCEFInjectionSetting = $state($useCEFInjection);
  let debugModeSetting = $state($debugMode);
  let cacheSelectedGridsSetting = $state($cacheSelectedGrids);
  let previewGridsOnClickSetting = $state($previewGridsOnClick);
  let languageSetting = $state($language);
  let appTypesSetting = $state([...$appTypes]);

  let autoGenLogoPosSetting = $state($autoGenLogoPos);

  /**
   * Saves the changed settings.
   */
  async function saveSettings(): Promise<void> {
    LogController.log("Saving settings...");

    $steamGridDBKey = steamGridKey !== "" ? steamGridKey : $steamGridDBKey;
    if ($steamGridDBKey !== "" && $needsSGDBAPIKey) $needsSGDBAPIKey = false;

    await SettingsController.set("steamGridDbApiKey", steamGridKey);

    // ? The key belongs to the selected user, switching to them loads it.
    if (selectedUserId === $activeUserId.toString()) {
      if ($steamKey !== steamAPIKey) steamApiKeyChanged = true;

      $steamKey = steamAPIKey;
      $needsSteamKey = $steamKey === "";
    }

    const steamApiKeyMapSetting =
      SettingsController.get<Record<string, string>>("steamApiKeyMap");
    steamApiKeyMapSetting[selectedUserId] = steamAPIKey;
    await SettingsController.set("steamApiKeyMap", steamApiKeyMapSetting);

    if (autoGenLogoPosSetting !== $autoGenLogoPos)
      $autoGenLogoPos = autoGenLogoPosSetting;

    if (languageSetting !== $language) $language = languageSetting;

    // ? The following ones might restart the app.
    if (steamInstallLocation === $steamInstallPath) {
      await SettingsController.set("steamInstallPath", steamInstallLocation);
    } else if (
      steamInstallLocation !== "" &&
      steamInstallLocation !== getSavedInstallPath()
    ) {
      $steamInstallPath = steamInstallLocation;
    }

    if (JSON.stringify(appTypesSetting) !== JSON.stringify($appTypes))
      $appTypes = [...appTypesSetting];

    if (debugModeSetting !== $debugMode) $debugMode = debugModeSetting;

    if (useCEFInjectionSetting !== $useCEFInjection) {
      $useCEFInjection = useCEFInjectionSetting;

      if (useCEFInjectionSetting) {
        CEFInjectionController.startCEFInjection(true);
      } else {
        CEFInjectionController.endCEFInjection();

        if (
          $sortGridsBy !== SortMethods.ALPHABETICAL &&
          $sortGridsBy !== SortMethods.LAST_PLAYED &&
          $sortGridsBy !== SortMethods.PLAYTIME
        ) {
          $sortGridsBy = SortMethods.ALPHABETICAL;
        }

        if (
          $filterGridsBy !== FilterMethods.NAME &&
          $filterGridsBy !== FilterMethods.APP_ID
        ) {
          $filterGridsBy = FilterMethods.NAME;
        }
      }
    }

    if (cacheSelectedGridsSetting !== $cacheSelectedGrids)
      $cacheSelectedGrids = cacheSelectedGridsSetting;

    if (previewGridsOnClickSetting !== $previewGridsOnClick)
      $previewGridsOnClick = previewGridsOnClickSetting;

    if (selectedUserId !== $activeUserId.toString())
      await AppController.changeSteamUser(selectedUserId);

    LogController.log("Saved settings.");
    if (await SettingsController.finishWriting()) $showInfoSnackbar({ message: t("Settings saved!") });
    hasChanges = false;

    onClose();
  }

  /**
   * Discards the changed settings.
   */
  function cancel(): void {
    LogController.log("Reverting settings...");

    selectedUserId = $activeUserId.toString();
    steamGridKey = $steamGridDBKey;
    steamAPIKey = $steamKey;
    steamInstallLocation = getSavedInstallPath();
    debugModeSetting = $debugMode;
    useCEFInjectionSetting = $useCEFInjection;
    appTypesSetting = [...$appTypes];
    cacheSelectedGridsSetting = $cacheSelectedGrids;
    previewGridsOnClickSetting = $previewGridsOnClick;
    autoGenLogoPosSetting = $autoGenLogoPos;
    languageSetting = $language;

    LogController.log("Reverted settings.");

    hasChanges = false;

    open = false;
  }

  /**
   * Opens the app's log directory.
   */
  async function openLogDirectory() {
    try {
      await RustInterop.openLogDirectory();
    } catch (e: any) {
      LogController.error(`Failed to open the log directory: ${e?.message ?? e}`);
    }
  }

  onMount(() => {
    activeUserIdUnsub = activeUserId.subscribe((id) => {
      selectedUserId = id.toString();
    });
    usersUnsub = steamUsers.subscribe((sUsers) => {
      users = Object.values(sUsers).map((user) => {
        return {
          label: user.PersonaName,
          data: user.id32,
        };
      });
      if (!selectedUserId) selectedUserId = $activeUserId.toString();
    });
  });

  onDestroy(() => {
    if (activeUserIdUnsub) activeUserIdUnsub();
    if (usersUnsub) usersUnsub();
  });
</script>

<ModalBody
  title={t("Settings")}
  {open}
  onClose={() => {
    open = false;
  }}
  onCloseEnd={onClose}
>
  {#snippet body()}
    <div class="content">
      <div
        class="scroll-container"
        use:isOverflowing={{ callback: (o) => (overflowing = o) }}
      >
        <div
          class="wrapper"
          style:width={overflowing ? "calc(100% - 0.5rem)" : "100%"}
        >
          <FilePathEntry
            label={t("Steam Install Path")}
            description={t("The root of your Steam installation. The default on Windows is <b>C:/Program Files (x86)/Steam</b> and <b>/home/deck/.steam/steam</b> on Linux. You must restart after changing this.")}
            value={steamInstallLocation}
            onChange={(path, isValid) => {
              steamInstallLocation = path;
              invalidFields.steamInstallLocation = !isValid;
              hasChanges = true;
            }}
            useValidator
            validPathMessage={t("Path is a valid Steam install")}
            validator={validateSteamPath}
            required
          />
          <TextFieldEntry
            label={t("SteamGrid Api Key")}
            description={t("Needed to load art from SteamGridDB.com. To create one, go to <a href=\"https://www.steamgriddb.com\">Steamgrid</a>, sign in and go to preferences, then API.")}
            value={steamGridKey}
            onChange={(value, isValid) => {
              steamGridKey = value;
              invalidFields.steamGridKey = !(value !== "" && isValid);
              hasChanges = true;
            }}
            required
          />
          <TextFieldEntry
            label={t("Steam Api key")}
            description={t("Used to load your games using Steam's web API (It's much faster). To create one, go to Steam's <a href=\"https://steamcommunity.com/dev/apikey\">key registration</a> page, sign in and create an api key.")}
            notes={t("Recommended for large libraries. It does <b>NOT</b> matter what domain you put in, It just needs to be a valid url. When in doubt do \"http://YOUR_STEAM_USERNAME.com\".")}
            value={steamAPIKey}
            onChange={(value, isValid) => {
              steamAPIKey = value;
              invalidFields.steamAPIKey = !isValid;
              hasChanges = true;
            }}
            canBeEmpty
          />
          <ToggleFieldEntry
            label={t("Use Steam Client")}
            description={t("Use the Steam Client to fetch games and enable additional features such as extra filter modes and more.")}
            value={useCEFInjectionSetting}
            onChange={(value) => {
              useCEFInjectionSetting = value;
              hasChanges = true;
            }}
            experimental
          />
          <ChecklistArrayEntry
            label={t("App Types to Display")}
            description={t("Choose which app types SARM will display.")}
            options={APP_TYPES}
            value={appTypesSetting}
            onChange={(value) => {
              appTypesSetting = value;
              hasChanges = true;
            }}
          />
          <ToggleFieldEntry
            label={t("Cache Selected Grids")}
            description={t("Enables saving previously selected grids.")}
            value={cacheSelectedGridsSetting}
            onChange={(value) => {
              cacheSelectedGridsSetting = value;
              hasChanges = true;
            }}
          >
            <Button
              label={t("Clear Cache")}
              onClick={AppController.clearCachedGrids}
            />
          </ToggleFieldEntry>
          <ToggleFieldEntry
            label={t("Preview Grids by Default")}
            description={t("Switches clicking on a grid to open the preview window instead of applying it.")}
            value={previewGridsOnClickSetting}
            onChange={(value) => {
              previewGridsOnClickSetting = value;
              hasChanges = true;
            }}
          />
          <DropdownEntry
            label={t("Language")}
            description={t("The language of Steam Art Manager.")}
            options={[
              { label: t("System"), data: "auto" },
              { label: "English", data: "en" },
              { label: "Deutsch", data: "de" },
            ]}
            value={languageSetting}
            onChange={(value) => {
              languageSetting = value as Language;
              hasChanges = true;
            }}
          />
          <DropdownEntry
            label={t("Steam User")}
            description={t("Determines which Steam account to edit grids for.")}
            options={users && users.length > 0
              ? users
              : [{ label: t("Loading..."), data: "placeholder" }]}
            value={users && users.length > 0 ? selectedUserId : "placeholder"}
            onChange={(id) => {
              selectedUserId = id;
              steamAPIKey =
                SettingsController.get<Record<string, string>>(
                  "steamApiKeyMap",
                )[id] ?? "";
              invalidFields.steamAPIKey = false;
              hasChanges = true;
            }}
          />
          <ToggleFieldEntry
            label={t("Automatically Generate Logo Config")}
            description={t("Steam is bugged for some users and doesn't display custom logos unless the logo config is present. Check this if you're running into that issue.")}
            value={autoGenLogoPosSetting}
            onChange={(value) => {
              autoGenLogoPosSetting = value;
              hasChanges = true;
            }}
            steamBug
          />
          <ToggleFieldEntry
            label={t("Debug Mode")}
            description={t("Enables the inspect element window and automatically opens it on launch.")}
            value={debugModeSetting}
            onChange={(value) => {
              debugModeSetting = value;
              hasChanges = true;
            }}
          />
        </div>
      </div>
    </div>
  {/snippet}

  {#snippet controls()}
    <Button label={t("Cancel")} onClick={cancel} width="46.5%" />
    <Button
      label={t("Save Changes")}
      onClick={saveSettings}
      width="46.5%"
      disabled={!canSave}
    />
    <IconButton label={t("Open log directory")} onClick={openLogDirectory}>
      <Folder style="height: 1rem; width: 1rem;" />
    </IconButton>
  {/snippet}
</ModalBody>

<style>
  .content {
    width: 37.5rem;
    padding-top: 0.75rem;

    max-height: 73vh;
  }

  .scroll-container {
    max-height: calc(73vh - 0.75rem);
    width: 100%;

    overflow-y: scroll;
  }

  .wrapper {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
</style>
