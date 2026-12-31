<script lang="ts">
  import { t } from "@i18n";
  import { Button, NumberInput, TextInput } from "@interactables";
  import { showInfoSnackbar } from "@stores/AppState";
  import type { GameStruct } from "@types";

  type Props = {
    /**
     * Returns false if the game can't be added.
     */
    onGameSave: (game: GameStruct) => boolean;
  };

  let { onGameSave }: Props = $props();

  // ? Steam stores them as unsigned 32 bit integers.
  const MAX_APP_ID = 0xffffffff;

  let gameName: string = $state("");
  let appId: number = $state(0);

  /**
   * Wrapper function for saving the manual game.
   */
  function saveWrapper(): void {
    const wasAdded = onGameSave({
      appid: appId,
      type: "Game",
      installed: true,
      name: gameName,
    });
    if (!wasAdded) return;

    $showInfoSnackbar({ message: t("Added {0}!", gameName) });
    gameName = "";
    appId = 0;
  }

  /**
   * Clears any user input.
   */
  function clear(): void {
    $showInfoSnackbar({ message: t("Cleared info.") });
    gameName = "";
    appId = 0;
  }
</script>

<div class="manual-add">
  <TextInput placeholder={t("Game Name")} bind:value={gameName} />
  <div class="description">
    {t("The name of the game you're adding. Try to be as accurate as possible.")}
  </div>
  <NumberInput label={t("App Id")} bind:value={appId} />
  <div class="description">
    {t("The appid of the game. You can find this by going to the game's steam page, and looking at the number in the url, or looking up \"what is the steam appid for GAME_NAME\".")}
  </div>

  <div class="buttons">
    <Button label={t("Clear")} onClick={clear} width="48.5%" />
    <Button
      label={t("Add Game")}
      onClick={saveWrapper}
      width="48.5%"
      disabled={gameName === "" || appId === 0 || appId > MAX_APP_ID}
    />
  </div>
</div>

<style>
  .manual-add {
    width: 100%;

    display: flex;
    flex-direction: column;
  }

  .description {
    width: calc(100% - 1.875rem);
    margin-top: 0.5rem;
    margin-bottom: 1.25rem;

    font-size: 0.875rem;

    background-color: var(--background-dark);
    border: 0.0625rem solid var(--foreground);
    border-radius: 0.25rem;

    padding: 0.5rem;
  }

  .buttons {
    margin-top: 0.875rem;
    width: calc(100% - 1.25rem);
    display: flex;
    justify-content: space-between;
    justify-self: flex-end;
  }
</style>
