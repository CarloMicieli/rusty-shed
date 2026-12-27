<script lang="ts">
  import ImageEditor from '#lib/components/image/ImageEditor.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { CoverFile } from '../services/PublicationsService';

  interface Props {
    /** Stored by whoever saves the publication, which has no id before that */
    cover: CoverFile | null;
  }

  let { cover = $bindable() }: Props = $props();

  let imageUrl = $state<string | null>(null);

  $effect(() => {
    if (!cover) return;
    const url = URL.createObjectURL(
      new Blob([new Uint8Array(cover.fileData)], { type: 'image/jpeg' })
    );
    imageUrl = url;
    return () => {
      imageUrl = null;
      URL.revokeObjectURL(url);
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
