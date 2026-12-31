<script lang="ts">
  import { t } from "@i18n";
  import { CacheController } from "@controllers";
  import { Button, Toggle } from "@interactables";
  import {
    gridType,
    manualSteamGames,
    nonSteamGames,
    showInfoSnackbar,
    steamGames,
  } from "@stores/AppState";
  import { showBatchApplyModal, showBatchApplyProgress } from "@stores/Modals";
  import { gridTypePlural } from "@utils";
  import ModalBody from "../modal-utils/ModalBody.svelte";
  import GameFilter from "../modal-utils/game-filter/GameFilter.svelte";

  let allSteamGames = $derived([...$steamGames, ...$manualSteamGames]);

  let allGridTypes = $state(false);

  let open = $state(true);
  let selectedGameIds: string[] = $state([]);

  /**
   * The function to run when the modal closes.
   */
  function onClose(): void {
    $showBatchApplyModal = false;
  }

  /**
   * Batch applies grids to all games.
   */
  function batchApply(): void {
    CacheController.batchApplyGrids(selectedGameIds, allGridTypes);
    $showBatchApplyProgress = true;
    onClose();
  }

  /**
   * Cancels batch applying grids.
   */
  function cancel(): void {
    $showInfoSnackbar({ message: t("Cancelled Batch Apply.") });
    onClose();
  }
</script>

<ModalBody
  title={t("Batch Apply {0}", t(gridTypePlural($gridType)))}
  {open}
  onClose={() => {
    open = false;
  }}
  onCloseEnd={onClose}
>
  {#snippet body()}
    <div class="content">
      <div class="upper">
        <div class="info">
          {t("Choose the games you would like to batch apply grids to.")}
        </div>
        <div class="toggle-container">
          <Toggle label={t("All Grid Types")} bind:value={allGridTypes} />
        </div>
      </div>
      <GameFilter
        steamGames={allSteamGames}
        nonSteamGames={$nonSteamGames}
        bind:selectedGameIds
      />
    </div>
  {/snippet}
  {#snippet controls()}
    <Button label={t("Cancel")} onClick={cancel} width="47.5%" />
    <Button
      label={t("Apply")}
      onClick={batchApply}
      width="47.5%"
      disabled={selectedGameIds.length === 0}
    />
  {/snippet}
</ModalBody>

<style>
  .content {
    min-width: 40rem;
  }

  .upper {
    margin-top: 0.5rem;
    width: 100%;

    display: flex;

    align-items: center;
    justify-content: space-between;
  }

  .toggle-container {
    margin-right: 0.25rem;
  }
  .info {
    font-size: 0.875rem;
    line-height: 0.875rem;

    text-align: center;
    vertical-align: center;
  }
</style>
