<script lang="ts">
  import { t } from "@i18n";
  import { AppController, DialogController } from "@controllers";
  import { Clean, Export, GameTiles, Import, Plus, Stack } from "@icons";
  import { IconButton } from "@interactables";
  import {
    canSave,
    isOnline,
    needsSGDBAPIKey,
    showErrorSnackbar,
  } from "@stores/AppState";
  import {
    showBatchApplyModal,
    showCleanGridsModal,
    showManualGamesModal,
    showToolsModal,
    showUpdateTilesModal,
  } from "@stores/Modals";
  import ModalBody from "./modal-utils/ModalBody.svelte";

  let open = $state(true);

  type Tool = {
    name: string;
    icon: any;
    onClick: () => Promise<void> | void;
  };

  /**
   * Asks the user to save their changes, if there are any.
   * @param question The question that is shown.
   * @returns Whether there are no unsaved changes left.
   */
  async function ensureSaved(question: string): Promise<boolean> {
    if (!$canSave) return true;

    const shouldSave = await DialogController.ask(
      "Found in Progress Changes",
      "WARNING",
      t(question),
      t("Yes"),
      t("No"),
    );

    return shouldSave && (await AppController.saveChanges()) && !$canSave;
  }

  /**
   * Wrapper function for handling when the Clean Grids action is selected.
   */
  async function onCleanGridsClick(): Promise<void> {
    if (await ensureSaved("You need to save your changes before cleaning. Would you like to save?")) $showCleanGridsModal = true;
  }

  /**
   * Wrapper function for handling when the Import action is selected.
   */
  async function onImportClick(): Promise<void> {
    if (await ensureSaved(
        "You need to save your changes before importing. Would you like to save?",
      )) await AppController.importGrids();
  }

  /**
   * Wrapper function for handling when the Export action is selected.
   */
  async function onExportClick(): Promise<void> {
    if (await ensureSaved(
        "You need to save your changes before exporting. Would you like to save?",
      )) await AppController.exportGrids();
  }

  /**
   * Opens Batch Apply if grids can be loaded.
   */
  function onBatchApplyClick(): void {
    if (AppController.isLoadingGames()) return;

    if (!$isOnline || !navigator.onLine) {
      $showErrorSnackbar({ message: t("Batch Apply needs an internet connection.") });
    } else if ($needsSGDBAPIKey) {
      $showErrorSnackbar({ message: t("Batch Apply needs a SteamGridDB API key.") });
    } else {
      $showBatchApplyModal = true;
    }
  }

  const toolsList: Tool[] = [
    {
      name: t("Export"),
      icon: Export,
      onClick: onExportClick,
    },
    {
      name: t("Import"),
      icon: Import,
      onClick: onImportClick,
    },
    {
      name: t("Batch Apply"),
      icon: Stack,
      onClick: onBatchApplyClick,
    },
    {
      name: t("Manage Manual Games"),
      icon: Plus,
      onClick: () => {
        $showManualGamesModal = true;
      },
    },
    {
      name: t("Clean Grids"),
      icon: Clean,
      onClick: onCleanGridsClick,
    },
    {
      name: t("Update Game Tiles"),
      icon: GameTiles,
      onClick: () => {
        $showUpdateTilesModal = true;
      },
    },
  ];

  /**
   * The function to run when the modal closes.
   */
  function onClose() {
    $showToolsModal = false;
  }
</script>

<ModalBody
  title={t("Tools")}
  {open}
  onClose={() => {
    open = false;
  }}
  onCloseEnd={onClose}
>
  {#snippet body()}
    <div class="content">
      {#each toolsList as tool}
        <IconButton
          label={tool.name}
          onClick={tool.onClick}
          height="5rem"
          width="5rem"
          tooltipPosition="bottom"
        >
          <tool.icon style="height: 2rem; width: 2rem;" />
        </IconButton>
      {/each}
    </div>
  {/snippet}
</ModalBody>

<style>
  .content {
    width: 25rem;

    display: grid;
    gap: 1.25rem;
    grid-template-columns: repeat(4, 1fr);
    grid-auto-flow: row;

    padding-top: 1rem;
  }
</style>
