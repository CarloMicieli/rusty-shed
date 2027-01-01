<script lang="ts">
  import { browser } from '$app/env';
  import type Cropper from 'cropperjs';
  import type { CropperSelection } from 'cropperjs';
  // NO CSS import — v2 uses Shadow DOM styles built-in
  import { Button } from '#lib/components/ui/button/index.ts';
  import FlipHorizontal2 from '@lucide/svelte/icons/flip-horizontal-2';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import {
    Dialog,
    DialogContent,
    DialogFooter,
    DialogHeader,
    DialogTitle
  } from '#lib/components/ui/dialog/index.ts';
  import {
    crop_dialog_title,
    crop_confirm,
    crop_use_original,
    crop_cancel,
    crop_aspect_free,
    crop_aspect_free_hint,
    crop_aspect_label,
    crop_aspect_standard_hint,
    crop_aspect_wide,
    crop_aspect_wide_hint,
    crop_flip_horizontal,
    crop_rotate_left,
    crop_rotate_right,
    crop_reset,
    error_image_too_large,
    upload_error_corrupted,
    upload_error_unknown,
    uploading
  } from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { encodeAvif } from '#lib/state/images.ts';
  import { log } from '#lib/tauri-logger.ts';
  import { frameWithRatio, intersection } from '#lib/utils/crop-frame.ts';
  import { AVIF_TYPE, imageTypeOf, isTooLarge, MAX_IMAGE_SIZE_MB } from '#lib/utils/image-types.ts';

  /** What the frame can be held to. A train is long and low, so its format is the widest. */
  const RATIOS = [
    { id: 'free', value: NaN, label: crop_aspect_free, hint: crop_aspect_free_hint },
    { id: '16:9', value: 16 / 9, label: () => '16:9', hint: crop_aspect_standard_hint },
    {
      id: '3:1',
      value: 3,
      label: () => `${crop_aspect_wide()} (3:1)`,
      hint: crop_aspect_wide_hint
    }
  ] as const;
  type Ratio = (typeof RATIOS)[number];

  // Module-level cache — not $state so setting it never re-triggers the $effect
  let _cropperCtor: (new (image: HTMLImageElement) => Cropper) | null = null;

  interface Props {
    imageSrc: string;
    fileName: string;
    /** Reads the file of the user, to store it as it is */
    readOriginal: () => Promise<SafeResult<Blob>>;
    /** Tells what the image belongs to */
    label: string;
    /** Starts with a frame around the picture, instead of a wide one with white sides */
    isCover?: boolean;
    onSave: (fileName: string, fileData: number[]) => Promise<SafeResult<unknown>>;
    onSaved: () => void;
    onCancel: () => void;
  }

  const {
    imageSrc,
    fileName,
    readOriginal,
    label,
    isCover = false,
    onSave,
    onSaved,
    onCancel
  }: Props = $props();

  /** Stays an AVIF when it is cropped, as it may be transparent. The others become a JPEG. */
  const isAvif = $derived(imageTypeOf(fileName) === AVIF_TYPE);

  let imageEl = $state<HTMLImageElement | null>(null);
  let cropperInstance: Cropper | null = null;
  let isReady = $state(false);
  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  let activeRatio = $state<Ratio['id']>('free');
  let resetKey = $state(0);

  const ratioHint = $derived(RATIOS.find(({ id }) => id === activeRatio)?.hint());

  /** Puts the frame on the edges of an image that is centered and fully visible */
  function frameImage(
    { naturalWidth, naturalHeight }: HTMLImageElement,
    { offsetWidth, offsetHeight }: HTMLElement,
    selection: CropperSelection
  ) {
    if (!naturalWidth || !naturalHeight) return;
    const scale = Math.min(offsetWidth / naturalWidth, offsetHeight / naturalHeight);
    const [width, height] = [naturalWidth * scale, naturalHeight * scale];
    selection.$change((offsetWidth - width) / 2, (offsetHeight - height) / 2, width, height);
  }

  // Use $effect instead of onMount: bits-ui Dialog renders content lazily,
  // so imageEl is null until the dialog actually opens and the <img> is mounted.
  // $effect re-runs whenever imageEl or resetKey changes.
  $effect(() => {
    void resetKey; // read to register dependency — incrementing triggers re-init
    if (!browser || !imageEl || !imageSrc) return;

    isReady = false;
    saveError = null;
    activeRatio = 'free';

    let stale = false;

    void (async () => {
      try {
        if (!_cropperCtor) {
          const cropperModule = await import('cropperjs');
          _cropperCtor = cropperModule.default as unknown as new (
            image: HTMLImageElement
          ) => Cropper;
        }

        // The dialog grows while it opens: measured too early, the frame would miss the edges
        const opening = imageEl.closest('[role="dialog"]')?.getAnimations?.() ?? [];
        await Promise.allSettled(opening.map(({ finished }) => finished));

        if (stale || !imageEl) return;

        const instance = new _cropperCtor(imageEl);
        cropperInstance = instance;

        // Stretch canvas to fill the aspect-ratio container so $center('contain') measures correctly
        const canvas = instance.getCropperCanvas();
        if (canvas) canvas.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;';

        const sel = instance.getCropperSelection()!;
        sel.aspectRatio = NaN;
        // initialCoverage = 1 → selection fills the full canvas, so the exported area always
        // includes the full container. For narrow images, the sides render as white (letterboxing).
        sel.initialCoverage = 1;
        sel.movable = true;
        sel.resizable = true;

        await instance.getCropperImage()!.$ready();

        if (!stale) {
          // Ensure the image is centered within the canvas, then center the selection over it.
          // $center('contain') scales the image to fit the canvas; sel.$center() re-centers the
          // selection so any manual resize still starts from a centered position.
          instance.getCropperImage()!.$center('contain');
          sel.$center();
          if (isCover && canvas) frameImage(imageEl, canvas, sel);
          isReady = true;
        }
      } catch (err: unknown) {
        if (!stale) {
          saveError = upload_error_corrupted();
          log.error(`[Images] Failed to open an image to crop: ${String(err)}`);
        }
      }
    })();

    return () => {
      stale = true;
      cropperInstance?.destroy();
      cropperInstance = null;
      isReady = false;
    };
  });

  /** Holds the frame to a ratio and reshapes it at once. A free frame stays as it is. */
  function chooseRatio({ id, value }: Ratio) {
    const selection = cropperInstance?.getCropperSelection();
    if (!isReady || !selection) return;
    activeRatio = id;
    selection.aspectRatio = value;
    if (id === 'free') return;

    const canvas = cropperInstance?.getCropperCanvas()?.getBoundingClientRect();
    const image = cropperInstance?.getCropperImage()?.getBoundingClientRect();
    if (!canvas || !image) return;
    const area = { x: 0, y: 0, width: canvas.width, height: canvas.height };
    const picture = {
      x: image.x - canvas.x,
      y: image.y - canvas.y,
      width: image.width,
      height: image.height
    };
    // Within what can be seen of the picture, as it may have been zoomed or moved
    const bounds = intersection(picture, area) ?? area;
    const { x, y, width, height } = frameWithRatio(value, selection, bounds);
    selection.$change(x, y, width, height);
  }

  function handleRotate(degrees: number) {
    cropperInstance?.getCropperImage()?.$rotate(degrees);
  }

  function handleFlip() {
    cropperInstance?.getCropperImage()?.$scale(-1, 1);
  }

  function handleCancel() {
    if (!isSaving) onCancel();
  }

  async function bytesOf(blob: Blob): Promise<number[]> {
    return Array.from(new Uint8Array(await blob.arrayBuffer()));
  }

  function drawWhite(ctx: CanvasRenderingContext2D, { width, height }: HTMLCanvasElement) {
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(0, 0, width, height);
  }

  async function saveCrop(selection: CropperSelection): Promise<SafeResult<unknown>> {
    const canvas = await selection.$toCanvas({
      // A cover is narrow: the same width would make it several times larger
      width: isCover ? 1200 : 2560,
      beforeDraw: isAvif ? undefined : drawWhite
    });
    const blob = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, isAvif ? 'image/png' : 'image/jpeg', 0.9)
    );
    if (!blob) throw new Error('toBlob returned null');

    const name = fileName.replace(/\.[^.]+$/, '');
    const fileData = await bytesOf(blob);
    if (!isAvif) return onSave(`${name}.jpg`, fileData);
    const encoded = await encodeAvif(fileData);
    return encoded.ok ? onSave(`${name}.avif`, encoded.data) : encoded;
  }

  async function saveOriginal(): Promise<SafeResult<unknown>> {
    const original = await readOriginal();
    if (!original.ok) return original;
    if (isTooLarge(original.data.size)) {
      const message = error_image_too_large({ maxSize: MAX_IMAGE_SIZE_MB });
      return { ok: false, error: { kind: 'business_rule', message, retryable: false } };
    }
    return onSave(fileName, await bytesOf(original.data));
  }

  async function save(run: () => Promise<SafeResult<unknown>>) {
    isSaving = true;
    saveError = null;

    try {
      const result = await run();
      if (!result.ok) {
        saveError = `${upload_error_unknown()}: ${getErrorMessage(result.error)}`;
        return;
      }
    } catch (err) {
      log.error(`[Images] Failed to save an image: ${String(err)}`);
      saveError = upload_error_unknown();
      return;
    } finally {
      isSaving = false;
    }
    onSaved();
  }

  function handleConfirm() {
    const selection = isReady ? cropperInstance?.getCropperSelection() : null;
    if (selection) void save(() => saveCrop(selection));
  }
</script>

<Dialog bind:open={() => true, (next) => !next && handleCancel()}>
  <DialogContent class="gap-3 sm:max-w-3xl">
    <DialogHeader>
      <DialogTitle>{crop_dialog_title()}</DialogTitle>
    </DialogHeader>

    <!-- Cropper canvas — aspect-[16/7] fills the panoramic shape of a locomotive -->
    <div
      class="relative aspect-[16/7] w-full rounded-md border border-white/10"
      style="background-color: var(--card); background-image: linear-gradient(45deg, var(--border) 25%, transparent 25%), linear-gradient(-45deg, var(--border) 25%, transparent 25%), linear-gradient(45deg, transparent 75%, var(--border) 75%), linear-gradient(-45deg, transparent 75%, var(--border) 75%); background-size: 16px 16px; background-position: 0 0, 0 8px, 8px -8px, -8px 0px;"
    >
      <!-- keyed by imageSrc so a new blob URL recreates the element, giving a fresh imageEl reference -->
      {#key imageSrc}
        <!-- svelte-ignore a11y_missing_attribute -->
        <img
          bind:this={imageEl}
          src={imageSrc}
          crossorigin="anonymous"
          class="block h-full w-full object-contain"
        />
      {/key}
    </div>

    <!-- Toolbar -->
    <div class="flex flex-wrap items-center gap-2">
      <!-- Aspect ratio segmented control -->
      <div
        role="group"
        aria-label={crop_aspect_label()}
        class="flex items-center gap-0.5 rounded-lg border border-border bg-muted p-0.5"
      >
        {#each RATIOS as ratio (ratio.id)}
          <Button
            size="sm"
            variant={activeRatio === ratio.id ? 'default' : 'ghost'}
            aria-pressed={activeRatio === ratio.id}
            aria-describedby="crop-ratio-hint"
            onclick={() => chooseRatio(ratio)}
            disabled={!isReady}
          >
            {ratio.label()}
          </Button>
        {/each}
      </div>

      <!-- Utility icon group: rotate + flip -->
      <div class="flex items-center gap-1 rounded-md border border-white/10 p-1">
        <Button
          size="icon"
          variant="ghost"
          onclick={() => handleRotate(-90)}
          disabled={!isReady}
          aria-label={crop_rotate_left()}
        >
          <RotateCcw class="size-4" />
        </Button>
        <Button
          size="icon"
          variant="ghost"
          onclick={() => handleRotate(90)}
          disabled={!isReady}
          aria-label={crop_rotate_right()}
        >
          <RotateCw class="size-4" />
        </Button>
        <Button
          size="icon"
          variant="ghost"
          onclick={handleFlip}
          disabled={!isReady}
          aria-label={crop_flip_horizontal()}
        >
          <FlipHorizontal2 class="size-4" />
        </Button>
      </div>

      <!-- Reset — visually separated via ml-auto -->
      <Button
        size="sm"
        variant="ghost"
        class="ml-auto"
        onclick={() => resetKey++}
        disabled={!isReady}
      >
        {crop_reset()}
      </Button>
    </div>

    <p id="crop-ratio-hint" class="text-sm text-muted-foreground" aria-live="polite">{ratioHint}</p>

    <!-- What the image belongs to -->
    <p class="font-mono text-xs text-zinc-600">{label}</p>

    {#if saveError}
      <p class="text-sm text-destructive">{saveError}</p>
    {/if}

    <DialogFooter>
      <Button variant="outline" onclick={handleCancel} disabled={isSaving}>{crop_cancel()}</Button>
      <Button variant="secondary" onclick={() => save(saveOriginal)} disabled={isSaving}>
        {crop_use_original()}
      </Button>

      <Button
        class="bg-amber-600 text-black hover:bg-amber-500 focus-visible:ring-amber-500"
        onclick={handleConfirm}
        disabled={!isReady || isSaving}
      >
        {#if isSaving}
          <Loader2 class="mr-2 h-4 w-4 animate-spin" />
          {uploading()}
        {:else}
          {crop_confirm()}
        {/if}
      </Button>
    </DialogFooter>
  </DialogContent>
</Dialog>
