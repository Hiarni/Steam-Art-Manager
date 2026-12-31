<script lang="ts">
  import { t } from "@i18n";
  import { AppController } from "@controllers";
  import { Cog, GitHub, Info, Refresh, Wrench } from "@icons";
  import { Button, IconButton } from "@interactables";
  import { canSave, isOnline, loadingSettings } from "@stores/AppState";
  import {
    showInfoModal,
    showSettingsModal,
    showToolsModal,
  } from "@stores/Modals";
  import { open } from "@tauri-apps/plugin-shell";
</script>

<div class="footer">
  <div class="info">
    <div style="margin-left: 0.5rem; text-align: center;">v{APP_VERSION}</div>
  </div>
  <div class="btns">
    {#if $canSave}
      <Button
        label={t("Save")}
        padding="0.25rem 0.75rem"
        highlight
        onClick={async () => {
          await AppController.saveChanges();
        }}
      />
      <Button
        label={t("Cancel")}
        padding="0.25rem 0.75rem"
        onClick={AppController.discardChanges}
      />
    {/if}
    {#if !$isOnline}
      <Button
        label={t("Go Online")}
        padding="0.25rem 0.75rem"
        onClick={AppController.tryGoOnline}
      />
    {/if}

    <IconButton
      label={t("Info")}
      onClick={() => {
        $showInfoModal = true;
      }}
    >
      <Info style="height: 0.75rem; width: 0.75rem;" />
    </IconButton>
    <IconButton
      label={t("View on GitHub")}
      onClick={() => open("https://github.com/Hiarni/Steam-Art-Manager")}
      tooltipPosition="auto"
    >
      <GitHub style="height: 0.75rem; width: 0.75rem;" />
    </IconButton>
    <IconButton label={t("Reload SARM")} onClick={AppController.reload}>
      <Refresh style="height: 0.75rem; width: 0.75rem;" />
    </IconButton>
    <IconButton
      label={t("Tools")}
      onClick={() => {
        $showToolsModal = true;
      }}
    >
      <Wrench style="height: 0.75rem; width: 0.75rem;" />
    </IconButton>
    <IconButton
      label={t("Settings")}
      onClick={() => {
        $showSettingsModal = true;
      }}
      disabled={$loadingSettings}
    >
      <Cog style="height: 0.75rem; width: 0.75rem;" />
    </IconButton>
  </div>
</div>

<style>
  .footer {
    height: 2rem;
    width: 100%;

    background: var(--background);
    user-select: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .info {
    display: flex;
    align-items: center;
    font-size: 0.75rem;
    opacity: 0.5;
  }
  .btns {
    display: flex;
    padding-right: 0.25rem;

    gap: 0.25rem;
  }
</style>
