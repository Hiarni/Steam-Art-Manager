<script lang="ts">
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
   * @param action What the user is about to do.
   * @returns Whether there are no unsaved changes left.
   */
  async function ensureSaved(action: string): Promise<boolean> {
    if (!$canSave) return true;

    const shouldSave = await DialogController.ask(
      "Found in Progress Changes",
      "WARNING",
      `You need to save your changes before ${action}. Would you like to save?`,
      "Yes",
      "No",
    );

    return shouldSave && (await AppController.saveChanges()) && !$canSave;
  }

  /**
   * Wrapper function for handling when the Clean Grids action is selected.
   */
  async function onCleanGridsClick(): Promise<void> {
    if (await ensureSaved("cleaning")) $showCleanGridsModal = true;
  }

  /**
   * Wrapper function for handling when the Import action is selected.
   */
  async function onImportClick(): Promise<void> {
    if (await ensureSaved("importing")) await AppController.importGrids();
  }

  /**
   * Opens Batch Apply if grids can be loaded.
   */
  function onBatchApplyClick(): void {
    if (!$isOnline || !navigator.onLine) {
      $showErrorSnackbar({ message: "Batch Apply needs an internet connection." });
    } else if ($needsSGDBAPIKey) {
      $showErrorSnackbar({ message: "Batch Apply needs a SteamGridDB API key." });
    } else {
      $showBatchApplyModal = true;
    }
  }

  const toolsList: Tool[] = [
    {
      name: "Export",
      icon: Export,
      onClick: AppController.exportGrids,
    },
    {
      name: "Import",
      icon: Import,
      onClick: onImportClick,
    },
    {
      name: "Batch Apply",
      icon: Stack,
      onClick: onBatchApplyClick,
    },
    {
      name: "Manage Manual Games",
      icon: Plus,
      onClick: () => {
        $showManualGamesModal = true;
      },
    },
    {
      name: "Clean Grids",
      icon: Clean,
      onClick: onCleanGridsClick,
    },
    {
      name: "Update Game Tiles",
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
  title={"Tools"}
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
