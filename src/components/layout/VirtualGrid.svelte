<script lang="ts" generics="T">
  import { scrollShadow } from "@directives";
  import { type Snippet } from "svelte";

  type Entry = {
    index: number;
    data: T;
  };

  // * Component Props.
  type Props = {
    items: T[];
    height?: string;
    width?: string;
    remItemHeight: number;
    remItemWidth: number;
    columnGap: number;
    rowGap: number;
    keyFunction?: (entry: Entry) => string | number;
    entry: Snippet<[T]>;
  };

  let {
    items,
    height = "100%",
    width = "100%",
    remItemHeight,
    remItemWidth,
    columnGap,
    rowGap,
    keyFunction = (entry: any) => entry.index,
    entry,
  }: Props = $props();

  let itemHeight = $derived(remItemHeight * 16);
  let itemWidth = $derived(remItemWidth * 16);

  // * Local State
  let viewport: HTMLElement | undefined = $state();
  let viewportHeight = $state(0);
  let viewportWidth = $state(0);
  let scrollTop = $state(0);

  // * All rows have the same height, so the visible ones can be calculated.
  let rowHeight = $derived(itemHeight + rowGap);
  let numColumns = $derived(
    Math.max(
      1,
      Math.floor((viewportWidth + columnGap) / (itemWidth + columnGap)),
    ),
  );
  let numRows = $derived(Math.ceil(items.length / numColumns));
  let startRow = $derived(
    Math.max(0, Math.min(Math.floor(scrollTop / rowHeight), numRows - 1)),
  );
  let endRow = $derived(
    Math.min(numRows, startRow + Math.ceil(viewportHeight / rowHeight) + 1),
  );

  let top = $derived(startRow * rowHeight);
  let bottom = $derived((numRows - endRow) * rowHeight);

  let visible = $derived(
    items
      .slice(startRow * numColumns, endRow * numColumns)
      .map((data, i) => ({ index: i + startRow * numColumns, data })),
  );

  // * The browser changes the scroll position on its own when there are less items.
  $effect(() => {
    if (numRows >= 0 && viewport) scrollTop = viewport.scrollTop;
  });
</script>

<div style="width: {width}; height: {height};">
  <svelte-virtual-grid-viewport
    style="height: {height}; --img-width: {itemWidth}px; --img-height: {itemHeight}px; --column-gap: {columnGap}px; --row-gap: {rowGap}px;"
    class="styled-scrollbar"
    onscroll={() => (scrollTop = viewport!.scrollTop)}
    use:scrollShadow={{ background: "--background" }}
    bind:clientHeight={viewportHeight}
    bind:clientWidth={viewportWidth}
    bind:this={viewport}
  >
    <svelte-virtual-grid-contents
      style="padding-top: {top}px; padding-bottom: {bottom}px;"
    >
      {#each visible as visibleEntry (keyFunction(visibleEntry))}
        <svelte-virtual-grid-entry>
          {@render entry(visibleEntry.data)}
        </svelte-virtual-grid-entry>
      {/each}
    </svelte-virtual-grid-contents>
  </svelte-virtual-grid-viewport>
</div>

<style>
  svelte-virtual-grid-viewport {
    position: relative;
    overflow-y: auto;
    -webkit-overflow-scrolling: touch;
    display: block;
  }

  svelte-virtual-grid-contents {
    width: 100%;
    display: grid;

    grid-template-columns: repeat(auto-fill, var(--img-width));

    row-gap: var(--row-gap);
    column-gap: var(--column-gap);

    grid-auto-flow: row;
    grid-auto-rows: var(--img-height);

    justify-content: center;
  }
</style>
