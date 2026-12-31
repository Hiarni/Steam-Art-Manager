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
    itemHeight: number;
    keyFunction?: (entry: Entry) => string | number;
    entry: Snippet<[T]>;
  };

  let {
    items,
    height = "100%",
    width = "100%",
    itemHeight,
    keyFunction = (entry: any) => entry.index,
    entry,
  }: Props = $props();

  // * Local State
  let viewport: HTMLElement | undefined = $state();
  let viewportHeight = $state(0);
  let scrollTop = $state(0);
  let measuredHeight = $state(0);

  // * All rows have the same height, so the visible ones can be calculated.
  let rowHeight = $derived(measuredHeight || itemHeight);
  let start = $derived(
    Math.max(0, Math.min(Math.floor(scrollTop / rowHeight), items.length - 1)),
  );
  let end = $derived(
    Math.min(items.length, start + Math.ceil(viewportHeight / rowHeight) + 1),
  );

  let top = $derived(start * rowHeight);
  let bottom = $derived((items.length - end) * rowHeight);

  let visible = $derived(
    items.slice(start, end).map((data, i) => ({ index: i + start, data })),
  );

  // * The browser changes the scroll position on its own when there are less items.
  $effect(() => {
    if (items.length >= 0 && viewport) scrollTop = viewport.scrollTop;
  });

  /**
   * Uses the real height of the rows once one is rendered.
   * @param row The rendered row.
   */
  function measure(row: HTMLElement): void {
    if (row.offsetHeight > 0) measuredHeight = row.offsetHeight;
  }
</script>

<div style="width: {width}; height: {height};">
  <svelte-virtual-list-viewport
    style="height: {height};"
    class="styled-scrollbar"
    use:scrollShadow={{ background: "--background" }}
    onscroll={() => (scrollTop = viewport!.scrollTop)}
    bind:clientHeight={viewportHeight}
    bind:this={viewport}
  >
    <svelte-virtual-list-contents
      style="padding-top: {top}px; padding-bottom: {bottom}px;"
    >
      {#each visible as row (keyFunction(row))}
        <svelte-virtual-list-row use:measure>
          {@render entry(row.data)}
        </svelte-virtual-list-row>
      {/each}
    </svelte-virtual-list-contents>
  </svelte-virtual-list-viewport>
</div>

<style>
  svelte-virtual-list-viewport {
    position: relative;
    overflow-y: auto;
    overflow-x: hidden;
    display: block;
  }

  svelte-virtual-list-contents {
    display: block;
  }

  svelte-virtual-list-row {
    margin-left: 0.625rem;
    margin-right: 0.625rem;
    display: flex;
  }
</style>
