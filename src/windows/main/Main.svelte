<script lang="ts">
  import { t } from "@i18n";
  import { Footer, Games, Grids, Modals, Options } from "@components";
  import {
    AppController,
    DialogController,
    LogController,
    RustInterop,
    SettingsController,
  } from "@controllers";
  import { canSave, isOnline } from "@stores/AppState";
  import { showUpdateModal, updateManifest } from "@stores/Modals";
  import { Window } from "@tauri-apps/api/window";
  import { exit } from "@tauri-apps/plugin-process";
  import { onDestroy, onMount } from "svelte";
  import { Splitpanes, type IPaneSizingEvent } from "svelte-splitpanes";

  let windowCloseUnsub: () => void = $state(() => {});

  /**
   * Handler for all main window errors.
   * @param e The error event.
   */
  function onError(e: ErrorEvent): void {
    const message = e.message;
    const fileName = e.filename;
    const columnNumber = e.colno;
    const lineNumber = e.lineno;

    LogController.error(
      `MainWindow: ${message} in ${fileName} at ${lineNumber}:${columnNumber}.`,
    );
  }

  /**
   * Handles panel resize events.
   * @param event The resize event.
   */
  async function handlePanelResize(event: CustomEvent<IPaneSizingEvent[]>) {
    if (event.detail) {
      await SettingsController.set("windowSettings.main.panels", {
        options: event.detail[0].size,
        games: event.detail[1].size,
        grids: event.detail[2].size,
      });
    }
  }

  let isAskingToClose = false;

  /**
   * Function to run when the user attempts to close the main window.
   */
  async function onCloseListener(): Promise<void> {
    if (isAskingToClose) return;

    if ($canSave) {
      isAskingToClose = true;
      const shouldQuit = await DialogController.ask(
        "Unsaved Changes!",
        "WARNING",
        t("You have unsaved changes! Quitting will cause you to loose them"),
        t("Confirm"),
        t("Cancel"),
      );
      isAskingToClose = false;
      if (shouldQuit) {
        const success = await exit(0);
        LogController.log(`Program exited: ${success}`);
      }
    } else {
      const success = await exit(0);
      LogController.log(`Program exited: ${success}`);
    }
  }

  /**
   * Looks for a new version. The app is usable in the meantime.
   */
  async function checkForUpdate(): Promise<void> {
    try {
      $updateManifest = await RustInterop.checkForUpdate();
      $showUpdateModal = $updateManifest !== null;
    } catch (e: any) {
      LogController.warn(`Failed to check for updates: ${e?.message ?? e}`);
    }
  }

  onMount(() => {
    window.addEventListener("error", onError);

    // * This is actually async but isn't typed properly.
    Window.getByLabel("main")!.then(async (appWindow) => {
      windowCloseUnsub = await appWindow!.onCloseRequested(async (event) => {
        event.preventDefault();
        await onCloseListener();
      });
    });

    $isOnline = navigator.onLine;

    (async () => {
      await AppController.setup();

      if (!$isOnline) {
        const wantsToContinue = await AppController.promptOffline();
        if (!wantsToContinue) exit(0);
      }

      AppController.init();
    })();

    if ($isOnline) checkForUpdate();
  });

  onDestroy(async () => {
    window.removeEventListener("error", onError);
    await AppController.destroy();

    if (windowCloseUnsub) windowCloseUnsub();
  });
</script>

<main>
  <Modals />
  <div class="content">
    <Splitpanes dblClickSplitter={false} on:resized={handlePanelResize}>
      <Options />

      <Games />

      <Grids />
    </Splitpanes>
  </div>
  <Footer />
</main>

<style>
  main {
    width: 100%;
    height: 100%;

    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    align-items: center;

    color: var(--font-color);

    transition: opacity 0.1s ease-in-out;
  }

  .content {
    width: 100%;
    height: calc(100% - 2rem);

    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    align-items: center;

    position: relative;
    z-index: 1;
  }
</style>
