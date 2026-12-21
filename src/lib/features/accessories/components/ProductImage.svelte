<script lang="ts">
  import { onMount } from 'svelte';
  import { commands } from '$lib/bindings';
  import type { ProductImageOwner } from '$lib/bindings';
  import ImageEditor from '$lib/components/image/ImageEditor.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface Props {
    /** Render it again, with `{#key}`, to show another product */
    owner: ProductImageOwner;
    title: string;
  }

  const { owner, title }: Props = $props();

  let imagePath = $state<string | null>(null);

  async function load() {
    try {
      imagePath = await commands.getProductImage(owner);
    } catch (err) {
      console.error('[Accessories] Failed to load the image:', err);
    }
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
  id={owner.id}
  {imagePath}
  alt={m.product_image_alt({ name: title })}
  editable
  isCover={owner.type === 'publication'}
  onSave={async (fileName, fileData) => {
    await commands.uploadProductImageBytes({ owner, fileName, fileData });
  }}
  onDelete={async () => {
    await commands.deleteProductImage(owner);
  }}
  onChanged={handleChanged}
/>
