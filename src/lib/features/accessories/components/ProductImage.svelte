<script lang="ts">
  import { onMount } from 'svelte';
  import type { ImageKind } from '#lib/bindings.ts';
  import ImageEditor from '#lib/components/image/ImageEditor.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { deleteImage, findImage, saveImage } from '#lib/state/images.ts';

  interface Props {
    /** Render it again, with `{#key}`, to show another product */
    image: ImageKind;
    title: string;
  }

  const { image, title }: Props = $props();

  let imagePath = $state<string | null>(null);

  async function load() {
    const found = await findImage(image);
    if (found.ok) imagePath = found.data;
  }

  async function handleChanged(change: 'saved' | 'deleted') {
    if (change === 'deleted') imagePath = null;
    else await load();
  }

  onMount(() => {
    void load();
  });
</script>

<ImageEditor
  id={image.id}
  {imagePath}
  alt={m.product_image_alt({ name: title })}
  editable
  isCover={image.kind === 'publication'}
  onSave={(fileName, fileData) => saveImage(image, fileName, fileData)}
  onDelete={() => deleteImage(image)}
  onChanged={handleChanged}
/>
