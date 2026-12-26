<script lang="ts">
  import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
  import { DrawerShell, DrawerHeader } from '#lib/components/drawer/index.ts';
  import { createImportController } from '#lib/features/backup/import/import.controller.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import ImportWizard from './ImportWizard.svelte';

  interface Props {
    open?: boolean;
    onClose?: () => void;
  }

  let { open = $bindable(false), onClose }: Props = $props();

  const controller = createImportController();

  function close() {
    if (controller.sessionId && !controller.result) void controller.cancelSession();
    controller.reset();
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

  <ImportWizard {controller} onFinish={close} />

  {#snippet footer({ requestClose: _ })}
    <!-- no drawer-level footer actions; the wizard steps own theirs -->
  {/snippet}
</DrawerShell>
