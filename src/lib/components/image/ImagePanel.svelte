<script lang="ts">
  import { onDestroy } from 'svelte';
  import { Button } from '$lib/components/ui/button';
  import * as Dialog from '$lib/components/ui/dialog';
  import Upload from '@lucide/svelte/icons/upload';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Box from '@lucide/svelte/icons/box';
  import { listen } from '@tauri-apps/api/event';
  import { readFile } from '@tauri-apps/plugin-fs';
  import * as m from '$lib/paraglide/messages';
  import { toaster } from '$lib/toaster';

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
    /** Changing it reads the file again */
    version?: number;
    onBrowseImage?: () => void;
    onDeleteImage?: () => void;
    onImageDropped?: (file: File, blobUrl: string) => void;
    onError?: (error: string) => void;
  }

  const {
    imagePath,
    imageUrl = null,
    alt,
    label = alt,
    editable = false,
    compact = false,
    version = 0,
    onBrowseImage,
    onDeleteImage,
    onImageDropped,
    onError
  }: Props = $props();

  let panel = $state<HTMLElement | null>(null);
  let dragState = $state(false);
  let isEnlarged = $state(false);
  let blobUrl = $state<string | null>(null);

  const src = $derived(imageUrl ?? (imagePath ? blobUrl : null));

  // Read the image directly from disk into a blob URL so the WebView asset
  // cache (which ignores query parameters) is bypassed completely.
  // Re-runs whenever imagePath or version changes (upload trigger).
  $effect(() => {
    const path = imagePath;
    void version; // register as dependency so upload bumps re-read

    if (!path) {
      if (blobUrl) URL.revokeObjectURL(blobUrl);
      blobUrl = null;
      return;
    }

    let stale = false;
    const ext = path.split('.').pop()?.toLowerCase() ?? 'jpg';
    const mime = extMimeMap[ext] ?? 'image/jpeg';

    void readFile(path)
      .then((bytes) => {
        if (stale) return;
        const prev = blobUrl;
        blobUrl = URL.createObjectURL(new Blob([bytes], { type: mime }));
        if (prev) URL.revokeObjectURL(prev);
      })
      .catch((err: unknown) => {
        if (!stale) console.error('[ImagePanel] readFile failed:', err);
      });

    return () => {
      stale = true;
    };
  });

  onDestroy(() => {
    if (blobUrl) URL.revokeObjectURL(blobUrl);
  });

  const extMimeMap: Record<string, string> = {
    jpg: 'image/jpeg',
    jpeg: 'image/jpeg',
    png: 'image/png',
    webp: 'image/webp'
  };
  const validMimeTypes = ['image/jpeg', 'image/png', 'image/webp'];
  const MAX_SIZE_MB = 50;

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

  $effect(() => {
    let unlistenEnter: (() => void) | undefined;
    let unlistenLeave: (() => void) | undefined;
    let unlistenDrop: (() => void) | undefined;
    let isDestroyed = false;

    listen<{ paths: string[]; position: unknown }>('tauri://drag-enter', () => {
      if (!editable || isCovered()) return;
      dragState = true;
    }).then((fn) => {
      if (isDestroyed) fn();
      else unlistenEnter = fn;
    });

    listen<{ paths: string[]; position: unknown }>('tauri://drag-leave', () => {
      dragState = false;
    }).then((fn) => {
      if (isDestroyed) fn();
      else unlistenLeave = fn;
    });

    listen<{ paths: string[]; position: unknown }>('tauri://drag-drop', async (event) => {
      dragState = false;
      if (!editable || isCovered()) return;

      const paths = event.payload.paths;
      if (paths.length === 0) return;

      const filePath = paths[0];
      const ext = filePath.split('.').pop()?.toLowerCase() ?? '';
      const mime = extMimeMap[ext];

      if (!mime || !validMimeTypes.includes(mime)) {
        toaster.error(m.upload_error_unsupported_format());
        return;
      }

      try {
        const bytes = await readFile(filePath);
        const blobUrl = URL.createObjectURL(new Blob([bytes], { type: mime }));
        const file = new File([bytes], filePath.split(/[\\/]/).pop() ?? 'image', { type: mime });
        onImageDropped?.(file, blobUrl);
      } catch {
        toaster.error(m.upload_error_unknown());
      }
    }).then((fn) => {
      if (isDestroyed) fn();
      else unlistenDrop = fn;
    });

    return () => {
      isDestroyed = true;
      unlistenEnter?.();
      unlistenLeave?.();
      unlistenDrop?.();
    };
  });

  function handleDragOver(e: DragEvent) {
    e.preventDefault();
    dragState = true;
  }

  function handleDragLeave() {
    dragState = false;
  }

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    dragState = false;

    const files = e.dataTransfer?.files;
    if (!files || files.length === 0) return;

    const file = files[0];

    if (!file.type.startsWith('image/')) {
      onError?.(m.upload_error_unsupported_format());
      return;
    }

    if (file.size > MAX_SIZE_MB * 1024 * 1024) {
      onError?.(m.error_image_too_large({ maxSize: MAX_SIZE_MB }));
      return;
    }

    const dropBlobUrl = URL.createObjectURL(file);
    onImageDropped?.(file, dropBlobUrl);
  }
</script>

<div
  bind:this={panel}
  class={[
    'hero-section relative overflow-hidden rounded-lg bg-muted',
    compact ? 'aspect-[3/2]' : imagePath || imageUrl ? 'aspect-[4/3] sm:aspect-[2/1]' : 'py-6',
    dragState && 'ring-2 ring-primary'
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
        <Button
          variant="secondary"
          size="sm"
          onclick={onBrowseImage}
          aria-label={m.replace_image()}
        >
          <Upload class="h-4 w-4" />
          {#if !compact}<span class="ml-2">{m.replace_image()}</span>{/if}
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
    <div class="flex h-full w-full items-center justify-center">
      {#if editable}
        <div class="flex flex-col items-center gap-3 px-2 text-center text-muted-foreground">
          <Box class={compact ? 'size-6' : 'size-8'} />
          {#if !compact || dragState}
            <p class="text-sm text-muted-foreground">
              {dragState ? m.drag_drop_image_here() : m.railway_model_no_image()}
            </p>
          {/if}
          <Button variant="secondary" size="sm" onclick={onBrowseImage}>
            <Upload class="mr-2 h-4 w-4" />
            {m.upload_image()}
          </Button>
        </div>
      {:else}
        <div class="flex flex-col items-center gap-2 text-muted-foreground">
          <Box class="size-8" />
          <p class="text-sm text-muted-foreground">{m.railway_model_no_image()}</p>
        </div>
      {/if}
    </div>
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
