<script lang="ts">
  import { t } from "@i18n";
  import { AppController, LogController } from "@controllers";
  import { Button } from "@interactables";
  import {
    appLibraryCache,
    manualSteamGames,
    originalAppLibraryCache,
    showErrorSnackbar,
    showInfoSnackbar,
    steamGames,
  } from "@stores/AppState";
  import { showUpdateTilesModal } from "@stores/Modals";
  import * as fs from "@tauri-apps/plugin-fs";
  import type { GameStruct } from "@types";
  import { onMount } from "svelte";
  import ModalBody from "./modal-utils/ModalBody.svelte";
  import GameFilter from "./modal-utils/game-filter/GameFilter.svelte";

  let open = $state(true);
  let appsWithTiles: Record<string, string> = $state({});

  let filteredSteamGames: GameStruct[] = $state([]);
  let selectedGameIds: string[] = $state([]);

  /**
   * The function to run when the modal closes.
   */
  function onClose(): void {
    $showUpdateTilesModal = false;
  }

  /**
   * Updates the tile for the chosen games
   */
  async function updateGameTiles(): Promise<void> {
    const appIconEntries = selectedGameIds.map((appid) => [
      appid,
      $appLibraryCache[appid].Icon,
    ]);
    const appIconsMap = Object.fromEntries(appIconEntries);

    const appTilePathEntries = selectedGameIds.map((appid) => [
      appid,
      appsWithTiles[appid],
    ]);
    const appTilePathsMap = Object.fromEntries(appTilePathEntries);

    const failedIds = await AppController.updateAppTiles(
      appIconsMap,
      appTilePathsMap,
    );

    if (failedIds.length > 0) {
      LogController.error(
        `Failed to update ${failedIds.length} tiles. Ids that failed: ${JSON.stringify(failedIds)}.`,
      );
      $showErrorSnackbar({
        message: t("Failed to update {0} tiles!", failedIds.length),
      });
    } else {
      LogController.log(`Updated ${selectedGameIds.length} tiles.`);
      $showInfoSnackbar({ message: t("Updated {0} tiles", selectedGameIds.length) });
      onClose();
    }
  }

  /**
   * Checks if a game uses a custom icon. Once saved, only the backup of the original one tells.
   * @param game The game to check.
   */
  async function hasCustomIcon(game: GameStruct): Promise<boolean> {
    const icon = $appLibraryCache[game.appid]?.Icon;
    if (!icon || icon === "REMOVE") return false;

    return (
      icon !== $originalAppLibraryCache[game.appid]?.Icon ||
      (await fs.exists(`${icon}.sarm-original`).catch(() => false))
    );
  }

  onMount(async () => {
    appsWithTiles = await AppController.getAppTiles();

    const gamesWithTiles = [...$steamGames, ...$manualSteamGames].filter(
      (game) => !!appsWithTiles[game.appid],
    );
    const hasIcon = await Promise.all(gamesWithTiles.map(hasCustomIcon));
    filteredSteamGames = gamesWithTiles.filter((_, i) => hasIcon[i]);
  });
</script>

<ModalBody
  title={t("Update Start Menu Tiles")}
  {open}
  onClose={() => {
    open = false;
  }}
  onCloseEnd={onClose}
>
  {#snippet body()}
    <div class="content">
      <div class="description">
        {t("Here you can batch update the game icons shown in your Operating System's start menu to match your custom icons shown in steam.")}
        <br />
        <br />
        {t("Games that show up below are the result of the following filters:")}
        <br />
        <ul>
          <li>{t("You already have a Start Menu shortcut for this game.")}</li>
          <li>{t("You have changed the icon for this game.")}</li>
        </ul>
      </div>
      <div class="view">
        <GameFilter
          steamGames={filteredSteamGames}
          bind:selectedGameIds
          showPlatforms={false}
          showFilters={false}
          noGamesMessage={t("No games with tiles/new icons were found.")}
        />
      </div>
    </div>
  {/snippet}
  {#snippet controls()}
    <Button label={t("Cancel")} onClick={onClose} width="48.5%" />
    <Button
      label={t("Update")}
      onClick={updateGameTiles}
      width="48.5%"
      disabled={selectedGameIds.length === 0}
    />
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

  .view {
    width: 100%;
  }
</style>
