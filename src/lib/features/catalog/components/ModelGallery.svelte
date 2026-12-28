<script lang="ts">
  import Star from '@lucide/svelte/icons/star';
  import ImageEditor from '#lib/components/image/ImageEditor.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { loadModelGalleryImage } from '#lib/state/images.ts';
  import { toaster } from '#lib/toaster.ts';
  import { ModelGalleryState } from '../ModelGalleryState.svelte';

  interface Props {
    modelId: string;
    /** What the images show */
    alt: string;
    editable?: boolean;
    /** Shows a failure; a toast by default */
    onError?: (error: string) => void;
  }

  const {
    modelId,
    alt,
    editable = false,
    onError = (error) => toaster.error(error)
  }: Props = $props();

  const gallery = new ModelGalleryState();
  const current = $derived(gallery.current);
  // A single image needs no strip, and is always the preferred one
  const hasSeveral = $derived(gallery.images.length > 1);

  const preferLabel = $derived(
    current?.isPreferred ? m.model_image_preferred() : m.model_image_set_preferred()
  );

  $effect(() => {
    void gallery.load(modelId);
  });

  async function handlePrefer() {
    const preferred = await gallery.preferCurrent();
    if (preferred.ok) toaster.success(m.model_image_preferred_changed());
    else onError(m.model_image_preferred_error());
  }
</script>

{#snippet preferButton()}
  {#if hasSeveral && current}
    <Button
      variant="secondary"
      size="sm"
      class="disabled:opacity-100"
      disabled={current.isPreferred}
      onclick={handlePrefer}
      aria-label={preferLabel}
      title={preferLabel}
    >
      <Star class={['h-4 w-4', current.isPreferred && 'fill-current text-primary']} />
    </Button>
  {/if}
{/snippet}

<div class="space-y-2">
  <ImageEditor
    id={modelId}
    imagePath={current?.path ?? null}
    {alt}
    label={m.railway_model_image_alt()}
    {editable}
    compact
    adds
    actions={preferButton}
    onSave={(fileName, fileData) => gallery.add(fileName, fileData)}
    onDelete={() => gallery.removeCurrent()}
    {onError}
  />

  {#if hasSeveral}
    <ul class="flex gap-2 overflow-x-auto p-1" aria-label={m.model_image_gallery()}>
      {#each gallery.images as image, index (image.id)}
        <li class="shrink-0">
          <button
            type="button"
            class={[
              'relative block rounded-sm outline-none focus-visible:ring-2 focus-visible:ring-ring',
              image.id === current?.id && 'ring-2 ring-primary'
            ]}
            aria-current={image.id === current?.id ? 'true' : undefined}
            onclick={() => gallery.select(image.id)}
          >
            <ModelThumbnail modelId={image.id} load={() => loadModelGalleryImage(image)} />
            <span class="sr-only">
              {m.model_image_show({ number: index + 1, total: gallery.images.length })}
            </span>
            {#if image.isPreferred}
              <span class="absolute top-0.5 right-0.5 rounded-full bg-background/80 p-0.5">
                <Star class="size-3 fill-current text-primary" aria-hidden="true" />
                <span class="sr-only">{m.model_image_preferred()}</span>
              </span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>
