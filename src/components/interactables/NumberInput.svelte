<script lang="ts">
  type Props = {
    label?: string;
    value: number;
  };

  let { label = "", value = $bindable() }: Props = $props();

  /**
   * Handles the field's input events. Everything except digits is ignored.
   * @param e The event.
   */
  function handleInput(e: Event): void {
    const input = e.target as HTMLInputElement;
    value = Number(input.value.replace(/\D/g, ""));
    input.value = value.toString();
  }
</script>

<div class="input">
  {#if label !== ""}
    <!-- svelte-ignore a11y_label_has_associated_control -->
    <label
      style="margin-right: 0.875rem; font-size: 0.875rem; user-select: none;"
      >{label}:</label
    >
  {/if}
  <input
    type="text"
    placeholder={value.toString()}
    {value}
    oninput={handleInput}
  />
</div>

<style>
  .input {
    margin: 0rem;

    display: flex;
    flex-direction: row;
    align-items: center;

    color: var(--font-color);
    font-size: 0.75rem;
  }

  .input > input {
    color: var(--font-color);
    background-color: var(--background-hover);
    border: 0.0625rem solid var(--foreground);
    border-radius: 0.25rem;
    outline: none;
    padding: 0.25rem;
    max-width: 8.75rem;

    transition:
      background-color 0.15s ease-in-out,
      border 0.15s ease-in-out;
  }
  .input > input:hover,
  .input > input:focus {
    background-color: var(--foreground);
    border: 0.0625rem solid var(--foreground-hover);
    outline: none;
  }
</style>
