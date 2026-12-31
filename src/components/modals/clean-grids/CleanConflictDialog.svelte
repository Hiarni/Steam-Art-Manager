<script lang="ts">
  import { t } from "@i18n";
  import { AppController, LogController } from "@controllers";
  import { Button } from "@interactables";
  import * as fs from "@tauri-apps/plugin-fs";
  import { onMount } from "svelte";
  import {
    cleanConflicts,
    showCleanConflictDialog,
  } from "../../../stores/Modals";
  import ModalBody from "../modal-utils/ModalBody.svelte";

  import { showErrorSnackbar, showInfoSnackbar } from "@stores/AppState";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { type CleanConflict } from "@types";
  import { CLEAN_CONFLICT_GRID_DIMENSIONS, IMAGE_FADE_OPTIONS } from "@utils";
  import Lazy from "svelte-lazy";

  let open = $state(true);
  let isRemoving = $state(false);
  let conflictNumber: number = $state(0);
  let conflict: CleanConflict | null | undefined = $state();
  let conflictGridType = $derived(conflict ? conflict.gridType : "");
  let fileAPath = $derived(conflict ? convertFileSrc(conflict.fileAPath) : "");
  let fileBPath = $derived(conflict ? convertFileSrc(conflict.fileBPath) : "");

  /**
   * Get the next grid conflict.
   */
  function getNextConflict(): CleanConflict | null {
    conflictNumber++;
    return $cleanConflicts.length > 0 ? $cleanConflicts.shift()! : null;
  }

  /**
   * Shows the next conflict, or finishes if there is none.
   */
  function showNextConflict(): void {
    conflict = getNextConflict();

    if (!conflict) {
      $showCleanConflictDialog = false;
      $cleanConflicts = [];
      $showInfoSnackbar({ message: t("Finished cleaning!") });
      LogController.log("Finished cleaning!");
      AppController.reloadGrids().then(AppController.updateDeletedShortcutIcons);
    }
  }

  /**
   * Removes one of the two conflicting files.
   * @param keepChoiceA If true, keep choice A, if false, keep choice B.
   */
  async function deleteGrid(keepChoiceA: boolean): Promise<void> {
    const { fileAPath, fileAName, fileBPath, fileBName } = conflict!;
    const [ keptPath, keptName ] = keepChoiceA ? [ fileAPath, fileAName ] : [ fileBPath, fileBName ];
    const removedPath = keepChoiceA ? fileBPath : fileAPath;

    if (isRemoving) return;
    isRemoving = true;
    try {
      await fs.remove(removedPath);
    } catch (e: any) {
      $showErrorSnackbar({ message: t("Failed to delete the grid.") });
      LogController.error(`Failed to delete ${removedPath}. Error: ${e?.message ?? e}`);
      return;
    } finally {
      isRemoving = false;
    }

    // ? With three or more files of the same type, the removed file is part of the following conflicts.
    for (const other of $cleanConflicts) {
      if (other.fileAPath === removedPath) {
        other.fileAPath = keptPath;
        other.fileAName = keptName;
      }
    }

    LogController.log(
      `Appid: ${conflict!.appid}. Keeping ${keepChoiceA ? conflict!.fileAName : conflict!.fileBName} and deleting ${keepChoiceA ? conflict!.fileBName : conflict!.fileAName}.`,
    );

    showNextConflict();
  }

  /**
   * Function to call when the user wants to keep both grids.
   */
  function keepBoth(): void {
    if (isRemoving) return;

    LogController.log(
      `Appid: ${conflict!.appid}. Keeping both ${conflict!.fileAName} and ${conflict!.fileBName}.`,
    );

    showNextConflict();
  }

  onMount(() => {
    conflict = getNextConflict();
    conflictGridType = conflict!.gridType;
    fileAPath = convertFileSrc(conflict!.fileAPath);
    fileBPath = convertFileSrc(conflict!.fileBPath);
  });
</script>

<ModalBody
  title={t("Conflict #{0}", conflictNumber)}
  {open}
  onClose={() => {
    open = false;
  }}
  canClose={false}
>
  {#snippet body()}
    <div class="content">
      <div class="description">{t("Choose which grid you would like to keep.")}</div>
      <div class="images {conflictGridType}">
        <div class="split">
          <div class="img-cont">
            <div
              class="img"
              class:logo-background={conflictGridType === "logo"}
              style="max-height: {CLEAN_CONFLICT_GRID_DIMENSIONS.heights[
                conflictGridType
              ]}rem;"
            >
              <Lazy
                height="{CLEAN_CONFLICT_GRID_DIMENSIONS.heights[
                  conflictGridType
                ]}rem"
                fadeOption={IMAGE_FADE_OPTIONS}
              >
                <img
                  src={fileAPath}
                  alt={t("Option {0}", 1)}
                  style="max-width: {CLEAN_CONFLICT_GRID_DIMENSIONS.widths[
                    conflictGridType
                  ]}rem; max-height: {CLEAN_CONFLICT_GRID_DIMENSIONS.heights[
                    conflictGridType
                  ]}rem; width: auto; height: auto;"
                />
              </Lazy>
            </div>
          </div>
          <div class="filename">{conflict?.fileAName}</div>
        </div>
        <div class="split">
          <div class="img-cont">
            <div
              class="img"
              class:logo-background={conflictGridType === "logo"}
              style="max-height: {CLEAN_CONFLICT_GRID_DIMENSIONS.heights[
                conflictGridType
              ]}rem;"
            >
              <Lazy
                height="{CLEAN_CONFLICT_GRID_DIMENSIONS.heights[
                  conflictGridType
                ]}rem"
                fadeOption={IMAGE_FADE_OPTIONS}
              >
                <img
                  src={fileBPath}
                  alt={t("Option {0}", 2)}
                  style="max-width: {CLEAN_CONFLICT_GRID_DIMENSIONS.widths[
                    conflictGridType
                  ]}rem; max-height: {CLEAN_CONFLICT_GRID_DIMENSIONS.heights[
                    conflictGridType
                  ]}rem; width: auto; height: auto;"
                />
              </Lazy>
            </div>
          </div>
          <div class="filename">{conflict?.fileBName}</div>
        </div>
      </div>
    </div>
  {/snippet}
  {#snippet controls()}
    <Button
      label={t(conflictGridType === "hero" ? "Keep Top" : "Keep Left")}
      onClick={() => {
        deleteGrid(true);
      }}
      disabled={isRemoving}
      width="30%"
    />
    <Button
      label={t(conflictGridType === "hero" ? "Keep Bottom" : "Keep Right")}
      onClick={() => {
        deleteGrid(false);
      }}
      disabled={isRemoving}
      width="30%"
    />
    <Button
      label={t("Keep Both")}
      onClick={keepBoth}
      disabled={isRemoving}
      width="30%"
    />
  {/snippet}
</ModalBody>

<style>
  /* done */
  .content {
    width: 37.5rem;
    height: calc(100% - 3.75rem);

    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    align-items: center;
  }

  .description {
    width: 100%;
    font-size: 0.875rem;
    margin-top: 0.5rem;
    margin-bottom: 0.5rem;
  }

  .images {
    width: 100%;

    display: flex;

    flex-direction: row;
    justify-content: space-around;

    gap: 0.625rem;
  }

  .images.hero {
    flex-direction: column;
    justify-content: flex-start;
  }

  .split {
    display: flex;
    flex-direction: column;
    align-items: center;

    gap: 0.625rem;
  }

  .images.hero .split {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .capsule {
    display: flex;
    flex-direction: row;
    height: calc(100% - 30.5rem);
  }

  .icon {
    display: flex;
    flex-direction: row;
    height: calc(100% - 30.5rem);
    max-width: 34.375rem;
  }

  .img-cont > .img {
    border-radius: 0.125rem;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }

  .logo-background {
    border-radius: 0.5rem;
    background-color: #a3a3a3;
    background-image: linear-gradient(
      140deg,
      #adadad 0%,
      #727272 50%,
      #535353 75%
    );
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  /* done */
  .buttons {
    margin-top: 0.875rem;
    width: 100%;
    display: flex;
    justify-content: space-between;
    justify-self: flex-end;
  }
</style>
