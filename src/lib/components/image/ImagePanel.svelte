<script lang="ts">
  import { onDestroy, onMount, type Snippet } from 'svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import ImagePlus from '@lucide/svelte/icons/image-plus';
  import Upload from '@lucide/svelte/icons/upload';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import * as m from '#lib/paraglide/messages.js';
  import { MAX_IMAGE_SIZE_MB } from '#lib/utils/image-types.ts';
  import { ImagePanelState, type DropHandlers } from './ImagePanelState.svelte';
  import ImagePlaceholder from './ImagePlaceholder.svelte';

  interface Props {
    imagePath: string | null;
    /** An image that is not stored yet, shown instead of the file */
    imageUrl?: string | null;
    alt: string;
    /** Accessible name of the whole panel */
    label?: string;
    editable?: boolean;
    /** A thumbnail that opens the full image */
    compact?: boolean;
    /** Whether a new image joins the others, instead of replacing this one */
    adds?: boolean;
    /** Changing it reads the file again */
    version?: number;
    /** More buttons, before those that change the image */
    actions?: Snippet;
    onBrowseImage?: () => void;
    onDeleteImage?: () => void;
    onImageDropped?: (file: File, src: string) => void;
    onError?: (error: string) => void;
  }

  const {
    imagePath,
    imageUrl = null,
    alt,
    label = alt,
    editable = false,
    compact = false,
    adds = false,
    version = 0,
    actions,
    onBrowseImage,
    onDeleteImage,
    onImageDropped,
    onError
  }: Props = $props();

  const image = new ImagePanelState();

  let panel = $state<HTMLElement | null>(null);
  let isEnlarged = $state(false);

  const browseLabel = $derived(adds ? m.model_image_add() : m.replace_image());
  const BrowseIcon = $derived(adds ? ImagePlus : Upload);

  const src = $derived(imageUrl ?? image.url);

  $effect(() => {
    void version; // the file may be another one, under the same path
    void image.show(imagePath);
  });

  /**
   * Tauri reports drops for the whole window, so a panel underneath a dialog
   * or another drawer has to ignore them.
   */
  function isCovered(): boolean {
    if (!panel) return true;
    const { left, top, width, height } = panel.getBoundingClientRect();
    const onTop = document.elementFromPoint(left + width / 2, top + height / 2);
    return onTop !== null && !panel.contains(onTop);
  }

  const drops: DropHandlers = {
    isTarget: () => editable && !isCovered(),
    onDropped: (file, src) => onImageDropped?.(file, src),
    onRefused: (reason) => {
      if (reason === 'format') onError?.(m.upload_error_unsupported_format());
      else if (reason === 'size')
        onError?.(m.error_image_too_large({ maxSize: MAX_IMAGE_SIZE_MB }));
      else if (reason === 'invalid') onError?.(m.refusal_invalid_image());
      else onError?.(m.upload_error_unknown());
    }
  };

  onMount(() => image.followDrags(drops));
  onDestroy(() => image.destroy());

  function handleDragOver(e: DragEvent) {
    e.preventDefault();
    image.isDraggedOver = true;
  }

  function handleDragLeave() {
    image.isDraggedOver = false;
  }

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    image.isDraggedOver = false;

    const file = e.dataTransfer?.files[0];
    if (file) image.accept(file, drops);
  }
</script>

<div
  bind:this={panel}
  class={[
    'hero-section relative overflow-hidden rounded-lg bg-muted',
    compact ? 'aspect-[3/2]' : imagePath || imageUrl ? 'aspect-[4/3] sm:aspect-[2/1]' : 'py-6',
    image.isDraggedOver && 'ring-2 ring-primary'
  ]}
  role={compact ? 'group' : 'img'}
  aria-label={label}
  ondragover={editable ? handleDragOver : undefined}
  ondragleave={editable ? handleDragLeave : undefined}
  ondrop={editable ? handleDrop : undefined}
>
  {#if src}
    <!-- Blurred backdrop: fills letterbox bars with a softened version of the image -->
    <img
      {src}
      alt=""
      aria-hidden="true"
      class="absolute inset-0 h-full w-full scale-110 object-cover opacity-60 blur-2xl"
    />
    <!-- Primary image: always fully visible, centered -->
    <img {src} {alt} class="absolute inset-0 z-10 h-full w-full object-contain" />
    {#if compact}
      <button
        type="button"
        class="absolute inset-0 z-10 cursor-zoom-in rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
        aria-label={m.railway_model_view_image()}
        onclick={() => (isEnlarged = true)}
      ></button>
    {/if}
    {#if editable}
      <div class={['absolute right-2 z-20 flex gap-2', compact ? 'bottom-2' : 'top-2']}>
        {@render actions?.()}
        <Button variant="secondary" size="sm" onclick={onBrowseImage} aria-label={browseLabel}>
          <BrowseIcon class="h-4 w-4" />
          {#if !compact}<span class="ml-2">{browseLabel}</span>{/if}
        </Button>
        {#if onDeleteImage}
          <Button
            variant="secondary"
            size="sm"
            onclick={onDeleteImage}
            aria-label={m.delete_image()}
          >
            <Trash2 class="h-4 w-4 text-destructive" />
          </Button>
        {/if}
      </div>
    {/if}
  {:else}
    <ImagePlaceholder
      text={image.isDraggedOver ? m.drag_drop_image_here() : undefined}
      compact={compact && editable && !image.isDraggedOver}
    >
      {#if editable}
        <Button variant="secondary" size="sm" onclick={onBrowseImage}>
          <Upload class="mr-2 h-4 w-4" />
          {m.upload_image()}
        </Button>
      {/if}
    </ImagePlaceholder>
  {/if}
</div>

{#if compact && src}
  <Dialog.Root bind:open={isEnlarged}>
    <Dialog.Content class="sm:max-w-4xl">
      <Dialog.Header>
        <Dialog.Title class="pr-8">{alt}</Dialog.Title>
      </Dialog.Header>
      <img {src} {alt} class="max-h-[75vh] w-full object-contain" />
    </Dialog.Content>
  </Dialog.Root>
{/if}
