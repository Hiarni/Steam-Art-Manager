<script lang="ts">
  import { t } from "@i18n";
  import { LogController } from "@controllers";
  import { Button } from "@interactables";
  import { showInfoSnackbar, steamInstallPath } from "@stores/AppState";
  import { steamPathModalClose } from "@stores/Modals";
  import { validateSteamPath } from "@utils";
  import ModalBody from "./modal-utils/ModalBody.svelte";
  import FilePathEntry from "./settings/FilePathEntry.svelte";

  let open = $state(true);
  let canSave = $state(false);

  let steamInstallLocation = $state($steamInstallPath);

  /**
   * Saves the selected install location.
   */
  async function saveInstallLocation(): Promise<void> {
    LogController.log("Setting Steam Install Location...");

    $steamInstallPath = steamInstallLocation;

    LogController.log("Steam Install Location set.");

    canSave = false;

    $showInfoSnackbar({ message: t("Steam Install Location saved!") });

    await $steamPathModalClose();
  }

  /**
   * Function to run on steam install location change.
   * @param path The updated installation path.
   * @param isValid Whether the new value is valid.
   */
  function onInstallLocationChange(path: string, isValid: boolean): void {
    if (isValid) {
      steamInstallLocation = path;
      canSave = true;
    } else {
      canSave = false;
    }
  }
</script>

<ModalBody
  title={t("Choose Your Steam Install Path")}
  {open}
  onClose={() => {
    open = false;
  }}
  canClose={false}
>
  {#snippet body()}
    <div class="content">
      <FilePathEntry
        label={t("Steam Install Path")}
        description={t("The root of your Steam installation. The default on Windows is <b>C:/Program Files (x86)/Steam</b> and <b>~/.steam/Steam</b> on Linux.")}
        value={steamInstallLocation}
        onChange={onInstallLocationChange}
        useValidator={true}
        validPathMessage={t("Path is a valid Steam install")}
        validator={validateSteamPath}
        required
      />
    </div>
  {/snippet}

  {#snippet controls()}
    <Button
      label={t("Save Changes")}
      onClick={saveInstallLocation}
      width="100%"
      disabled={!canSave}
    />
  {/snippet}
</ModalBody>

<style>
  .content {
    width: 37.5rem;
    height: calc(100% - 3.75rem);
    padding-top: 1rem;

    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    align-items: center;
  }
</style>
