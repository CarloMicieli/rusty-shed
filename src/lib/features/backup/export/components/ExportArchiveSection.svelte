<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import Upload from '@lucide/svelte/icons/upload';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { exportController } from '../export.controller.svelte';
  import { ImportDrawer } from '#lib/features/backup/import/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  let importDrawerOpen = $state(false);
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
        disabled={exportController.isExporting}
        onclick={() => void exportController.handleExport()}
      >
        {#if exportController.isExporting}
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
        disabled={exportController.isExporting}
        onclick={() => (importDrawerOpen = true)}
      >
        <Upload aria-hidden="true" />
        {m.export_archive_import_button()}
      </Button>
    </div>
  </div>
</section>

<ImportDrawer bind:open={importDrawerOpen} />
