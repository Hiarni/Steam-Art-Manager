<script lang="ts">
  import { t } from "@i18n";
  import { CacheController } from "@controllers";
  import { Button, SearchBar } from "@interactables";
  import { Table } from "@layout";
  import {
    needsSGDBAPIKey,
    showErrorSnackbar,
    showInfoSnackbar,
  } from "@stores/AppState";
  import type { GameStruct, SGDBGame } from "@types";
  import SearchEntry from "./SearchEntry.svelte";

  type Props = {
    /**
     * Returns false if the game can't be added.
     */
    onGameSave: (game: GameStruct) => boolean;
  };

  let { onGameSave }: Props = $props();

  let searchQuery: string = $state("");
  let selectedGame: SGDBGame | null = $state(null);
  let results: SGDBGame[] = $state([]);
  let latestRequest = 0;

  /**
   * Function to run when a game is selected.
   * @param game The game to select.
   */
  function onGameSelect(game: SGDBGame): void {
    selectedGame = game;
  }

  /**
   * Searches SGDB based on the provided query.
   * @param query The query to use.
   */
  async function searchGame(query: string): Promise<void> {
    const currentRequest = ++latestRequest;
    const searchRes =
      query === "" ? [] : await CacheController.searchForGame(query);

    // ? Responses can arrive in a different order.
    if (currentRequest !== latestRequest) return;

    if (!searchRes) $showErrorSnackbar({ message: t("Request Timed Out!") });
    results = (searchRes ?? []).filter((game) => game.types.includes("steam"));
  }

  /**
   * Wrapper function for saving the users selection.
   */
  async function saveWrapper(): Promise<void> {
    // ? The selection can change while the appid is loading.
    const game = selectedGame!;
    const appid = await CacheController.getAppidForSGDBGame(game);

    if (appid) {
      const wasAdded = onGameSave({
        appid: parseInt(appid),
        type: "Game",
        installed: true,
        name: game.name,
      });
      if (!wasAdded) return;

      $showInfoSnackbar({ message: t("Added {0}!", game.name) });
      selectedGame = null;
      results = [];
      searchQuery = "";
    } else {
      selectedGame = null;
      $showErrorSnackbar({ message: t("No appid found for the selected game!") });
    }
  }

  /**
   * Clears any user input.
   */
  function clear(): void {
    $showInfoSnackbar({ message: t("Cleared selection.") });
    selectedGame = null;
    results = [];
    searchQuery = "";
  }
</script>

<div class="search-add">
  {#if $needsSGDBAPIKey}
    <div class="description">
      <b
        >{t("Please provide a SteamGridDB API key in settings if you would like to use the game search!")}</b
      >
    </div>
  {:else}
    <SearchBar
      label={t("Game Search")}
      bind:value={searchQuery}
      onChange={searchGame}
      reversed
    />
    <div class="description">
      {t("Search SteamGridDB for a game with the provided name. (You need to hit enter to apply the search)")}
    </div>
    <div class="table-cont">
      <Table height="19.75rem">
        {#snippet header()}
          <div class="name">{t("Name")}</div>
        {/snippet}
        {#snippet data()}
          <span class="entries">
            {#each results as game (game.id)}
              <SearchEntry
                {game}
                isSelected={selectedGame?.id === game.id}
                onSelect={onGameSelect}
              />
            {/each}
          </span>
        {/snippet}
      </Table>
    </div>

    <div class="buttons">
      <Button label={t("Clear")} onClick={clear} width="47.5%" />
      <Button
        label={t("Add Selected")}
        onClick={saveWrapper}
        disabled={!selectedGame}
        width="47.5%"
      />
    </div>
  {/if}
</div>

<style>
  .search-add {
    width: 100%;

    display: flex;
    flex-direction: column;
  }

  .description {
    width: calc(100% - 1.25rem);
    margin-top: 0.5rem;
    margin-bottom: 0.25rem;

    font-size: 0.875rem;
  }

  .table-cont {
    width: calc(100% - 0.5rem);
  }

  .name {
    margin-left: 0.25rem;
  }

  .buttons {
    margin-top: 0.875rem;
    width: calc(100% - 0.5rem);
    display: flex;
    justify-content: space-between;
    justify-self: flex-end;
  }

  .entries {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
</style>
