<script lang="ts">
  import { t } from "@i18n";
  import { AppController } from "@controllers";
  import { Button, DropDown } from "@interactables";
  import {
    manualSteamGames,
    nonSteamGames,
    selectedCleanGridsPreset,
    steamGames,
  } from "../../../stores/AppState";
  import { showCleanGridsModal } from "../../../stores/Modals";
  import ModalBody from "../modal-utils/ModalBody.svelte";
  import GameFilter from "../modal-utils/game-filter/GameFilter.svelte";

  let allSteamGames = $derived([...$steamGames, ...$manualSteamGames]);

  let open = $state(true);
  let presets = [
    { label: t("Clean"), data: "clean" },
    { label: t("Custom"), data: "custom" },
  ];

  let selectedGameIds: string[] = $state([]);
  // ? Kept here, the filter is removed while another preset is selected.
  let manualChoices: Record<string, boolean> = $state({});

  /**
   * The function to run when the modal closes.
   */
  function onClose(): void {
    $showCleanGridsModal = false;
  }

  /**
   * Cleans out the undesired grids.
   */
  function cleanGrids(): void {
    AppController.cleanDeadGrids($selectedCleanGridsPreset, selectedGameIds);
    onClose();
  }

  /**
   * The function to run when the process is canceled.
   */
  function cancel(): void {
    onClose();
  }
</script>

<ModalBody
  title={t("Clean Grids")}
  {open}
  onClose={() => {
    open = false;
  }}
  onCloseEnd={onClose}
>
  {#snippet body()}
    <div class="content">
      <div class="description">
        {t("Here you can tidy up your custom artwork.")}<br />
        <ul>
          <li>
            <b>{t("Clean")}</b>{t(": Deletes grids for games that don't exist (ex: demos, deleted non steam games, etc)")}
          </li>
          <li>
            <b>{t("Custom")}</b>{t(": Allows you to customize which games you want to delete the grids for.")}
          </li>
        </ul>
      </div>
      <div class="options">
        <DropDown
          label={t("Preset")}
          options={presets}
          bind:value={$selectedCleanGridsPreset}
          width="7.5rem"
          showTooltip={false}
        />
      </div>
      <div class="view">
        {#if $selectedCleanGridsPreset === "custom"}
          <GameFilter
            steamGames={allSteamGames}
            nonSteamGames={$nonSteamGames}
            bind:selectedGameIds
            bind:manualChoices
            showFilters={false}
          />
        {/if}
      </div>
    </div>
  {/snippet}
  {#snippet controls()}
    <Button label={t("Cancel")} onClick={cancel} width="48.5%" />
    <Button label={t("Clean")} onClick={cleanGrids} width="48.5%" />
  {/snippet}
</ModalBody>

<style>
  .content {
    width: 37.5rem;
    height: calc(100% - 3.75rem);

    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    align-items: center;

    gap: 0.5rem;
  }

  .description {
    width: 100%;
    font-size: 0.875rem;
    margin-top: 0.5rem;
  }

  .description ul {
    margin: 0rem;
    padding-left: 1.25rem;
    font-size: 0.875rem;
  }

  .description li {
    margin-top: 0.25rem;
  }

  .options {
    width: 100%;
  }

  .view {
    width: 100%;
  }
</style>
