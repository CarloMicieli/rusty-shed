<script lang="ts">
  import ImageEditor from '#lib/components/image/ImageEditor.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { showImage } from '#lib/state/images.ts';
  import { AVIF_TYPE, imageTypeOf } from '#lib/utils/image-types.ts';
  import type { CoverFile } from '../services/PublicationsService';

  interface Props {
    /** Stored by whoever saves the publication, which has no id before that */
    cover: CoverFile | null;
  }

  let { cover = $bindable() }: Props = $props();

  let imageUrl = $state<string | null>(null);

  $effect(() => {
    if (!cover) return;
    const type = imageTypeOf(cover.fileName) ?? 'image/jpeg';
    const image = new Blob([new Uint8Array(cover.fileData)], { type });
    let isCurrent = true;
    let url: string | null = null;

    function show(src: string) {
      // Only the URLs of blobs keep something in memory
      if (!isCurrent) return URL.revokeObjectURL(src);
      url = src;
      imageUrl = src;
    }

    if (type === AVIF_TYPE) void showImage(image).then((shown) => shown.ok && show(shown.data));
    else show(URL.createObjectURL(image));

    return () => {
      isCurrent = false;
      imageUrl = null;
      if (url) URL.revokeObjectURL(url);
    };
  });
</script>

<div class="space-y-1">
  <p class="text-[10px] font-bold text-muted-foreground uppercase">{m.publications_cover()}</p>
  <ImageEditor
    {imageUrl}
    alt={m.publications_cover()}
    editable
    isCover
    onSave={async (fileName, fileData) => {
      cover = { fileName, fileData };
      return { ok: true, data: null };
    }}
    onDelete={async () => {
      cover = null;
      return { ok: true, data: null };
    }}
  />
</div>
