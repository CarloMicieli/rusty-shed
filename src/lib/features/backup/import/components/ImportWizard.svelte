<script lang="ts">
  /** The three steps of an import: choose the archive, check it, read the outcome. */
  import { Skeleton } from '#lib/components/ui/skeleton/index.ts';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { ImportController } from '../import.controller.svelte';
  import ImportDropZone from './ImportDropZone.svelte';
  import ImportPreview from './ImportPreview.svelte';
  import ImportReport from './ImportReport.svelte';

  const collectionState = getCollectionContext();

  interface Props {
    controller: ImportController;
    /** The import was cancelled, or its report closed. Tells whether anything was imported. */
    onFinish?: (imported: boolean) => void;
  }

  const { controller, onFinish }: Props = $props();

  async function handleFileSelected(filePath: string) {
    await controller.analyzePackage(filePath);
    await controller.getPreview();
  }

  async function handleConfirm() {
    await controller.executeImport();
    if (controller.result) void collectionState.forceRefresh();
  }

  async function handleCancel() {
    await controller.cancelSession();
    onFinish?.(false);
  }

  function handleCloseReport() {
    const status = controller.result?.status;
    controller.reset();
    onFinish?.(status === 'success' || status === 'successWithWarnings');
  }
</script>

{#if controller.result}
  <ImportReport result={controller.result} onClose={handleCloseReport} />
{:else if controller.preview}
  <ImportPreview
    preview={controller.preview}
    onConfirm={handleConfirm}
    onCancel={() => void handleCancel()}
    loading={controller.isLoading}
  />
{:else if controller.isLoading || controller.sessionId}
  <div class="space-y-3" role="status">
    <p class="text-sm text-muted-foreground">{m.import_reading()}</p>
    <Skeleton class="h-40 w-full" />
  </div>
{:else}
  <ImportDropZone onFileSelected={handleFileSelected} error={controller.fatalError ?? undefined} />
{/if}
