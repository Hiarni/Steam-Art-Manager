<script lang="ts">
  import { t } from "@i18n";
  import { CacheController } from "@controllers";
  import { scrollShadow } from "@directives";
  import { GridLoadingSkeleton, Paginator } from "@layout";
  import {
    currentPlatform,
    dbFilters,
    gridImageSize,
    gridType,
    selectedGameAppId,
    selectedGameName,
    selectedSteamGridGameId,
    showCachedGrids,
    userSelectedGrids,
    type DBFilters,
  } from "@stores/AppState";
  import { type SGDBImage } from "@types";
  import { GRID_DIMENSIONS, gridTypePlural } from "@utils";
  import { onDestroy, onMount } from "svelte";
  import { writable } from "svelte/store";
  import Grid from "./Grid.svelte";

  type Props = {
    hasCustomName: boolean;
  };

  let { hasCustomName }: Props = $props();

  let isLoading = $state(true);
  let totalGrids: number = $state(0);
  const currentPage = writable<number>(0);
  let grids: SGDBImage[] = $state([]);

  // ? Older versions could save the same grid multiple times.
  let selectedGameGrids = $derived([
    ...new Map(
      ($userSelectedGrids?.[$selectedGameAppId]?.[$gridType] ?? []).map(
        (grid) => [grid.id, grid],
      ),
    ).values(),
  ]);

  let latestRequest = 0;
  let isDestroyed = false;

  let gridDimensions = $derived(GRID_DIMENSIONS[$gridImageSize]);

  let imageWidth = $derived(
    gridDimensions.widths[$gridType] + gridDimensions.padding,
  );
  let imageHeight = $derived(
    gridDimensions.heights[$gridType] +
      gridDimensions.padding +
      gridDimensions.heightOffset,
  );

  /**
   * Handles loading new grids when the user scrolls to the bottom.
   */
  function fetchGrids(gameId: string, page: number, filters: DBFilters) {
    const currentRequest = ++latestRequest;

    if (gameId !== "None") {
      isLoading = true;
      CacheController.fetchGrids(
        $selectedGameAppId,
        true,
        gameId,
        $gridType,
        page,
        filters,
      ).then((unfilteredGrids) => {
        // ? Responses can arrive in a different order.
        if (currentRequest !== latestRequest) return;

        totalGrids = unfilteredGrids.total;
        grids = unfilteredGrids.images;
        isLoading = false;
      });
    }
  }

  $effect(() => {
    fetchGrids($selectedSteamGridGameId, $currentPage, $dbFilters);
  });

  onMount(() => {
    if ($selectedSteamGridGameId === "None") {
      const appId = $selectedGameAppId;

      CacheController.chooseSteamGridGameId(
        $selectedGameAppId,
        $selectedGameName,
        $currentPlatform,
        true,
        hasCustomName,
      ).then((sgdbGameId) => {
        if (isDestroyed || appId !== $selectedGameAppId) return;

        $selectedSteamGridGameId = sgdbGameId;
        if (sgdbGameId === "None") isLoading = false;
      });
    }
  });

  onDestroy(() => {
    isDestroyed = true;
    latestRequest++;
  });
</script>

<div class="page-container">
  <div class="scroll-wrapper">
    <div
      class="scroll-container"
      use:scrollShadow={{ background: "--background-dark" }}
    >
      {#if isLoading}
        <div
          class="game-grid"
          style="--img-width: {imageWidth}rem; --img-height: {imageHeight}rem;"
        >
          {#each new Array(100) as _}
            <GridLoadingSkeleton />
          {/each}
        </div>
      {:else if $showCachedGrids}
        {#if selectedGameGrids.length > 0}
          <div
            class="game-grid"
            style="--img-width: {imageWidth}rem; --img-height: {imageHeight}rem;"
          >
            {#each selectedGameGrids as grid (`${$selectedSteamGridGameId}|${grid.id}|${$gridType}`)}
              <Grid {grid} />
            {/each}
          </div>
        {:else}
          <div class="message">
            {t(
              "No previously selected {0} were found.",
              t(gridTypePlural($gridType)),
            )}
          </div>
        {/if}
      {:else if grids.length > 0}
        <div
          class="game-grid"
          style="--img-width: {imageWidth}rem; --img-height: {imageHeight}rem;"
        >
          {#each grids as grid (`${$selectedSteamGridGameId}|${grid.id}|${$gridType}`)}
            <Grid {grid} />
          {/each}
        </div>
      {:else}
        <div class="message">
          {t(
            "No results for {0} were found with your filters.",
            t(gridTypePlural($gridType)),
          )}
        </div>
      {/if}
    </div>
  </div>
  <Paginator
    bind:currentPage={$currentPage}
    totalResults={totalGrids}
    resultsPerPage={CacheController.SGDB_GRID_RESULT_LIMIT}
    disabled={$showCachedGrids}
  />
</div>

<style>
  .page-container {
    height: 100%;
    width: 100%;
  }

  .scroll-wrapper {
    height: calc(100% - 5rem);
    width: 100%;

    position: relative;
  }

  .game-grid {
    width: 100%;
    display: grid;

    grid-template-columns: repeat(auto-fit, var(--img-width));
    row-gap: 1rem;
    column-gap: 1rem;
    grid-auto-flow: row;
    grid-auto-rows: var(--img-height);

    justify-content: center;
  }

  .scroll-container {
    height: 100%;
    width: 100%;

    overflow: auto;
  }

  .message {
    width: 100%;
    text-align: center;
    opacity: 0.5;
    padding-top: 3.25rem;
  }
</style>
