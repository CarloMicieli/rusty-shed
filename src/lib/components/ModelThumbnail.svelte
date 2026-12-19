<script lang="ts">
  import TrainFront from '@lucide/svelte/icons/train-front';
  import type { Attachment } from 'svelte/attachments';
  import { cn } from '$lib/utils.js';
  import { getCachedImage } from '$lib/state/image-cache';
  import { loadModelImage } from '$lib/utils/model-image';

  interface Props {
    modelId: string;
    class?: string;
  }

  const { modelId, class: className }: Props = $props();

  let loaded = $state<{ modelId: string; url: string | null } | null>(null);
  // Never show the previous model's photo while the next one loads
  const src = $derived(
    loaded?.modelId === modelId ? loaded.url : (getCachedImage(modelId) ?? null)
  );

  /** Reads the photo only once the thumbnail is on screen, so long tables stay cheap. */
  function loadWhenVisible(id: string): Attachment {
    return (node) => {
      let stale = false;
      const observer = new IntersectionObserver(
        (entries) => {
          if (!entries.some((entry) => entry.isIntersecting)) return;
          observer.disconnect();
          void loadModelImage(id).then((url) => {
            if (!stale) loaded = { modelId: id, url };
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
  {@attach loadWhenVisible(modelId)}
  class={cn(
    'flex h-11 w-16 items-center justify-center overflow-hidden rounded-sm bg-muted text-muted-foreground',
    className
  )}
>
  {#if src}
    <img {src} alt="" class="h-full w-full object-contain" />
  {:else}
    <TrainFront class="size-1/3" aria-hidden="true" />
  {/if}
</div>
