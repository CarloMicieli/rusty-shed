<script lang="ts">
  /** The three steps of an import: choose the archive, check it, read the outcome. */
  import { onDestroy } from 'svelte';
  import { Skeleton } from '#lib/components/ui/skeleton/index.ts';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import { getWishlistContext } from '#lib/features/wishlists/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { ImportMode } from '#lib/bindings.ts';
  import type { ImportState } from '../ImportState.svelte';
  import ImportDropZone from './ImportDropZone.svelte';
  import ImportPreview from './ImportPreview.svelte';
  import ImportReport from './ImportReport.svelte';

  interface Props {
    importer: ImportState;
    /** The import was cancelled, or its report closed. Tells whether anything was imported. */
    onFinish?: (imported: boolean) => void;
  }

  const { importer, onFinish }: Props = $props();

  const collection = getCollectionContext();
  const wishlists = getWishlistContext();

  // The backend would keep the archive open
  onDestroy(() => void importer.cancel());

  async function handleConfirm(mode: ImportMode) {
    await importer.import(mode);
    if (!importer.result) return;
    // The other pages load what they show when they open
    void collection.forceRefresh();
    void wishlists.fetchWishlists();
  }

  async function handleCancel() {
    await importer.cancel();
    onFinish?.(false);
  }

  function handleCloseReport() {
    const status = importer.result?.status;
    void importer.cancel();
    onFinish?.(status === 'success' || status === 'successWithWarnings');
  }
</script>

{#if importer.result}
  <ImportReport result={importer.result} onClose={handleCloseReport} />
{:else if importer.preview}
  <ImportPreview
    preview={importer.preview}
    onConfirm={handleConfirm}
    onCancel={() => void handleCancel()}
    loading={importer.isImporting}
  />
{:else if importer.isReading}
  <div class="space-y-3" role="status">
    <p class="text-sm text-muted-foreground">{m.import_reading()}</p>
    <Skeleton class="h-40 w-full" />
  </div>
{:else}
  <ImportDropZone {importer} />
{/if}
