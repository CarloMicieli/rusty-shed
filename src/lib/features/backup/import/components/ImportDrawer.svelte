<script lang="ts">
  import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
  import { DrawerShell, DrawerHeader } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { ImportState } from '../ImportState.svelte';
  import ImportWizard from './ImportWizard.svelte';

  interface Props {
    open?: boolean;
    onClose?: () => void;
  }

  let { open = $bindable(false), onClose }: Props = $props();

  const importer = new ImportState();

  function close() {
    // It goes on, and its report is still to come
    if (importer.isImporting) return;
    void importer.cancel();
    open = false;
    onClose?.();
  }
</script>

<DrawerShell {open} onClose={close} size="xl" labelledby="import-drawer-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="import-drawer-title"
      title={m['import.title']()}
      icon={ArchiveRestore}
      onClose={requestClose}
    />
  {/snippet}

  <ImportWizard {importer} onFinish={close} />

  {#snippet footer({ requestClose: _ })}
    <!-- no drawer-level footer actions; the wizard steps own theirs -->
  {/snippet}
</DrawerShell>
