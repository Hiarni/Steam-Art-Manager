<script lang="ts">
  import { t } from "@i18n";
  import { AppController, CacheController } from "@controllers";
  import { Plus } from "@icons";
  import { CurrentGridImage } from "@layout";
  import {
    activeUserId,
    currentPlatform,
    Platforms,
    selectedGameAppId,
    selectedSteamGridGameId,
    showErrorSnackbar,
    showInfoSnackbar,
  } from "@stores/AppState";
  import { showOriginalGridsModal } from "@stores/Modals";
  import { GridTypes } from "@types";
  import { onMount } from "svelte";
  import ModalBody from "./modal-utils/ModalBody.svelte";

  const STEAM_API_FILES = {
    Capsule: "library_600x900_2x.jpg",
    "Wide Capsule": "header.jpg",
    Hero: "library_hero.jpg",
    Logo: "logo.png",
  };

  /**
   * The function to run when the modal closes.
   */
  function onClose(): void {
    $showOriginalGridsModal = false;
  }

  let open = true;
  let imageSources = $state({
    Capsule: "",
    "Wide Capsule": "",
    Hero: "",
    Logo: "",
  });

  let loadingType = $state("");

  // ? The Steam appid, non steam games have a different one.
  let steamAppid: string | null = null;

  async function setOriginalAsset(type: GridTypes) {
    const imageSource = imageSources[type as keyof typeof imageSources];
    if (!steamAppid || !imageSource || loadingType !== "") return;

    const gameId = $selectedGameAppId;
    const userId = $activeUserId;
    loadingType = type;

    try {
      const localPath = await CacheController.cacheOriginalAsset(
        steamAppid,
        imageSource,
        type,
      );

      // ? The user could have been switched during the download.
      if (localPath !== "" && $activeUserId === userId && AppController.setCustomArt(localPath, type, gameId)) {
        $showInfoSnackbar({ message: t("Asset applied!") });
      }
    } finally {
      loadingType = "";
    }
  }

  async function load() {
    steamAppid = $selectedGameAppId;

    if ($currentPlatform === Platforms.NON_STEAM) {
      steamAppid =
        $selectedSteamGridGameId === "None"
          ? null
          : await CacheController.getAppidForSGDBGame({
              id: parseInt($selectedSteamGridGameId),
              name: "",
              types: [],
              verified: true,
              numResultPages: 0,
            });
    }

    if (!steamAppid) {
      $showErrorSnackbar({ message: t("No Steam version of this game found!") });
      return;
    }

    const baseUrl = `https://steamcdn-a.akamaihd.net/steam/apps/${steamAppid}`;
    imageSources = {
      Capsule: `${baseUrl}/${STEAM_API_FILES.Capsule}`,
      "Wide Capsule": `${baseUrl}/${STEAM_API_FILES["Wide Capsule"]}`,
      Hero: `${baseUrl}/${STEAM_API_FILES.Hero}`,
      Logo: `${baseUrl}/${STEAM_API_FILES.Logo}`,
    };
  }

  onMount(() => {
    load();
  });
</script>

<ModalBody
  title={t("Original Steam Assets")}
  open={true}
  onClose={() => {
    open = false;
  }}
  onCloseEnd={onClose}
>
  {#snippet body()}
    <div class="content">
      <div class="other-grids-container">
        <div class="left-col">
          <div class="set-container">
            <CurrentGridImage
              gridType={GridTypes.CAPSULE}
              src={imageSources[GridTypes.CAPSULE]}
              selected={loadingType === GridTypes.CAPSULE}
            />
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
              class="image-control"
              onclick={(e) => {
                e.stopPropagation();
                setOriginalAsset(GridTypes.CAPSULE);
              }}
              use:AppController.tippy={{
                content: t("Apply"),
                placement: "right",
                onShow: AppController.onTippyShow,
              }}
            >
              <Plus style="width: 1.125rem; height: 1.125rem" />
            </div>
          </div>
          <!-- <CurrentGridImage gridType={GridTypes.ICON} src={imageSources[GridTypes.ICON]} /> -->
        </div>
        <div class="right-col">
          <div class="set-container">
            <CurrentGridImage
              gridType={GridTypes.WIDE_CAPSULE}
              src={imageSources[GridTypes.WIDE_CAPSULE]}
              selected={loadingType === GridTypes.WIDE_CAPSULE}
            />
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
              class="image-control"
              onclick={(e) => {
                e.stopPropagation();
                setOriginalAsset(GridTypes.WIDE_CAPSULE);
              }}
              use:AppController.tippy={{
                content: t("Apply"),
                placement: "right",
                onShow: AppController.onTippyShow,
              }}
            >
              <Plus style="width: 1.125rem; height: 1.125rem" />
            </div>
          </div>
          <div class="set-container">
            <CurrentGridImage
              gridType={GridTypes.LOGO}
              src={imageSources[GridTypes.LOGO]}
              selected={loadingType === GridTypes.LOGO}
            />
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
              class="image-control"
              onclick={(e) => {
                e.stopPropagation();
                setOriginalAsset(GridTypes.LOGO);
              }}
              use:AppController.tippy={{
                content: t("Apply"),
                placement: "right",
                onShow: AppController.onTippyShow,
              }}
            >
              <Plus style="width: 1.125rem; height: 1.125rem" />
            </div>
          </div>
        </div>
      </div>
      <div class="hero-container">
        <div class="set-container">
          <CurrentGridImage
            gridType={GridTypes.HERO}
            src={imageSources[GridTypes.HERO]}
            selected={loadingType === GridTypes.HERO}
          />
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="image-control"
            onclick={(e) => {
              e.stopPropagation();
              setOriginalAsset(GridTypes.HERO);
            }}
            use:AppController.tippy={{
              content: t("Apply"),
              placement: "right",
              onShow: AppController.onTippyShow,
            }}
          >
            <Plus style="width: 1.125rem; height: 1.125rem" />
          </div>
        </div>
      </div>
    </div>
  {/snippet}
</ModalBody>

<style>
  .content {
    width: 43.75rem;
  }

  .other-grids-container {
    display: flex;
  }

  .set-container {
    position: relative;
  }

  .image-control {
    border-radius: 0.375rem;

    height: 1.25rem;
    width: 1.25rem;

    padding: 0.375rem;

    display: flex;
    align-items: center;
    justify-content: center;

    fill: var(--font-color);

    background-color: var(--background);

    opacity: 0.8;

    position: absolute;
    right: 0.875rem;
    bottom: 0.375rem;
  }
  .image-control:hover {
    cursor: pointer;
    opacity: 1;
  }
</style>
