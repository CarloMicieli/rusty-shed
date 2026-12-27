<script lang="ts">
  import { PageHeader } from '#lib/components/index.ts';
  import { ImportState, ImportWizard } from '#lib/features/backup/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  const importer = new ImportState();
</script>

<svelte:head>
  <title>{m['import.title']()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m['import.title']()}
      subtitle={m.app_settings()}
      description={m.import_page_description()}
    />
  </div>

  <div class="pt-4 md:pt-6">
    <ImportWizard {importer} />
  </div>
</div>
