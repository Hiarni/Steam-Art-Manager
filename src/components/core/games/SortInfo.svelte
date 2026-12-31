<script lang="ts">
  import { getLocale, t } from "@i18n";
  import { sortGridsBy } from "@stores/AppState";
  import {
    ExperimentalSortMethods,
    SortMethods,
    type GameStruct,
  } from "@types";

  type Props = {
    game: GameStruct;
  };

  let { game }: Props = $props();

  function formatDate(date: number | undefined): string {
    if (date) {
      const asDate = new Date(0);
      asDate.setUTCSeconds(date);

      return asDate.toLocaleDateString(getLocale(), {
        year: "numeric",
        month: "numeric",
        day: "numeric",
      });
    }

    return t("Unknown");
  }

  function formatTime(time: number | undefined): string {
    if (time) {
      const hours = time / 60;

      if (hours > 2) {
        return t(
          "{0} hours",
          hours.toLocaleString(getLocale(), {
            minimumFractionDigits: 1,
            maximumFractionDigits: 1,
            useGrouping: false,
          }),
        );
      }

      const minutes = Math.round(time);
      return t(minutes === 1 ? "{0} minute" : "{0} minutes", minutes);
    }

    return t("Never Played");
  }

  function formatReviewScore(score: number | undefined): string {
    if (score) {
      return `${score}%`;
    }

    return t("Unknown");
  }
</script>

{#if $sortGridsBy !== SortMethods.ALPHABETICAL}
  <div class="sort-info">
    {#if $sortGridsBy === SortMethods.LAST_PLAYED}
      <div>{formatDate(game.lastPlayed)}</div>
    {:else if $sortGridsBy === SortMethods.PLAYTIME}
      <div>{formatTime(game.playtime)}</div>
    {:else if $sortGridsBy === ExperimentalSortMethods.PURCHASE_DATE}
      <div>{formatDate(game.purchaseDate)}</div>
    {:else if $sortGridsBy === ExperimentalSortMethods.RELEASE_DATE}
      <div>{formatDate(game.releaseDate)}</div>
    {:else if $sortGridsBy === ExperimentalSortMethods.STEAM_REVIEW_SCORE}
      <div>{formatReviewScore(game.steamReviewScore)}</div>
    {/if}
  </div>
{/if}

<style>
  .sort-info {
    width: 100%;
    height: 1rem;
    line-height: 1rem;

    text-overflow: ellipsis;
    overflow: hidden;
    white-space: nowrap;

    text-align: center;
  }
</style>
