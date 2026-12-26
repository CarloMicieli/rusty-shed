<script lang="ts">
  import TrainFront from '@lucide/svelte/icons/train-front';
  import type { Component } from 'svelte';
  import type { Attachment } from 'svelte/attachments';
  import { cn } from '#lib/utils.js';
  import { getCachedImage, imageVersion } from '#lib/state/image-cache.ts';
  import { loadModelImage } from '#lib/utils/model-image.ts';

  interface Props {
    /** The id of a railway model, or of what `load` can find an image for */
    modelId: string;
    /** Finds the URL of the image */
    load?: (id: string) => Promise<string | null>;
    /** Shown when there is no image */
    icon?: Component<{ class?: string; 'aria-hidden'?: 'true' }>;
    class?: string;
  }

  const {
    modelId,
    load = loadModelImage,
    icon: Icon = TrainFront,
    class: className
  }: Props = $props();

  const version = $derived(imageVersion(modelId));

  let loaded = $state.raw<{ modelId: string; version: number; url: string | null } | null>(null);
  // Never show the previous photo while the next one loads
  const src = $derived(
    loaded?.modelId === modelId && loaded.version === version
      ? loaded.url
      : (getCachedImage(modelId) ?? null)
  );

  /** Reads the photo only once the thumbnail is on screen, so long tables stay cheap. */
  function loadWhenVisible(id: string, version: number): Attachment {
    return (node) => {
      let stale = false;
      const observer = new IntersectionObserver(
        (entries) => {
          if (!entries.some((entry) => entry.isIntersecting)) return;
          observer.disconnect();
          void load(id).then((url) => {
            if (!stale) loaded = { modelId: id, version, url };
          });
        },
        { rootMargin: '200px' }
      );
      observer.observe(node);
      return () => {
        stale = true;
        observer.disconnect();
      };
    };
  }
</script>

<div
  {@attach loadWhenVisible(modelId, version)}
  class={cn(
    'flex h-11 w-16 items-center justify-center overflow-hidden rounded-sm bg-muted text-muted-foreground',
    className
  )}
>
  {#if src}
    <img {src} alt="" class="h-full w-full object-contain" />
  {:else}
    <Icon class="size-1/3" aria-hidden="true" />
  {/if}
</div>
