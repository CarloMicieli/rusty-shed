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
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m['import.title']()}
      subtitle={m.app_settings()}
      description={m.import_page_description()}
    />
  </div>

  <div class="lg:pt-6">
    <ImportWizard {importer} />
  </div>
</div>
