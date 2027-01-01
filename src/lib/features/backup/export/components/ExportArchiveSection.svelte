<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import Upload from '@lucide/svelte/icons/upload';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { isContentAddress } from '#lib/utils/content-address.ts';
  import ImportDrawer from '../../import/components/ImportDrawer.svelte';
  import { getExportContext } from '../ExportState.svelte';

  const exporter = getExportContext();

  let importDrawerOpen = $state(false);

  async function handleExport() {
    const result = await exporter.export();
    if (!result.ok) {
      toaster.error({
        title: m.export_archive_error({ error: getErrorMessage(result.error) }),
        description: exporter.leftBrokenFile ? m.export_archive_error_broken_file() : undefined
      });
    } else if (result.data) {
      const path = result.data.archivePath;
      toaster.success({
        title: isContentAddress(path)
          ? m.export_archive_success_no_path()
          : m.export_archive_success({ path })
      });
    }
  }
</script>

<section
  aria-labelledby="export-archive-title"
  class="rounded-lg border border-border bg-card p-4 md:p-6"
>
  <h2 id="export-archive-title" class="text-xl font-semibold">{m.export_archive_title()}</h2>

  <div class="mt-2 divide-y divide-border">
    <div class="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between sm:gap-6">
      <p class="max-w-prose text-sm text-muted-foreground">{m.export_archive_export_hint()}</p>
      <Button
        class="sm:min-w-44"
        disabled={exporter.isExporting}
        onclick={() => void handleExport()}
      >
        {#if exporter.isExporting}
          <Loader2 class="animate-spin" aria-hidden="true" />
          {m.export_archive_exporting()}
        {:else}
          <Download aria-hidden="true" />
          {m.export_archive_button()}
        {/if}
      </Button>
    </div>

    <div class="flex flex-col gap-3 pt-4 sm:flex-row sm:items-center sm:justify-between sm:gap-6">
      <p class="max-w-prose text-sm text-muted-foreground">{m.export_archive_import_hint()}</p>
      <Button
        variant="outline"
        class="sm:min-w-44"
        disabled={exporter.isExporting}
        onclick={() => (importDrawerOpen = true)}
      >
        <Upload aria-hidden="true" />
        {m.export_archive_import_button()}
      </Button>
    </div>
  </div>
</section>

<ImportDrawer bind:open={importDrawerOpen} />
