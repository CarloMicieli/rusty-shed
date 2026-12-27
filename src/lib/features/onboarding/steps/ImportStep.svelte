<script lang="ts">
  /** How the collection begins: empty, from an archive, or from a Google Drive backup. */
  import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import CloudDownload from '@lucide/svelte/icons/cloud-download';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { ImportState, ImportWizard } from '#lib/features/backup/index.ts';
  import { isCloudBackupAvailable } from '#lib/features/cloud-backup/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getToastMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import DriveRestore from '../components/DriveRestore.svelte';
  import type { OnboardingState } from '../OnboardingState.svelte';

  interface Props {
    onboarding: OnboardingState;
    onBack: () => void;
    onComplete: () => void;
  }

  const { onboarding, onBack, onComplete }: Props = $props();

  const importer = new ImportState();

  let view = $state<'choice' | 'archive' | 'drive' | 'restored'>('choice');
  let failure = $state.raw<NormalizedError | null>(null);

  const busy = $derived(
    onboarding.isBusy || importer.isChoosing || importer.isReading || importer.isImporting
  );

  async function openArchive() {
    failure = null;
    const result = await onboarding.prepareImport();
    if (result.ok) view = 'archive';
    else failure = result.error;
  }

  async function handleRestored() {
    // The restore closed the database, which opens again when the app restarts by itself
    view = 'restored';
    const result = await onboarding.complete();
    if (!result.ok) failure = result.error;
  }

  function handleImportFinished(imported: boolean) {
    if (imported) onComplete();
    else view = 'choice';
  }

  async function handleBack() {
    if (view === 'choice') {
      onBack();
      return;
    }
    await importer.cancel();
    view = 'choice';
  }
</script>

{#snippet Choice(Icon: typeof TrainFront, title: string, caption: string, onclick: () => void)}
  <button
    type="button"
    class="flex w-full items-center gap-4 rounded-lg border border-border p-4 text-left transition-colors outline-none hover:border-primary focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60"
    disabled={busy}
    {onclick}
  >
    <Icon size={24} class="shrink-0 text-primary" aria-hidden="true" />
    <span class="min-w-0 flex-1">
      <span class="block font-medium">{title}</span>
      <span class="block text-sm text-muted-foreground">{caption}</span>
    </span>
    <ChevronRight size={18} class="shrink-0 text-muted-foreground" aria-hidden="true" />
  </button>
{/snippet}

<div class="space-y-6">
  {#if failure}
    <p
      class="rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm break-words"
      role="alert"
    >
      {getToastMessage(failure)}
    </p>
  {/if}

  {#if view === 'choice'}
    <div class="space-y-3">
      {@render Choice(
        TrainFront,
        m.onboarding_skip_start_fresh(),
        m.onboarding_skip_start_fresh_helper(),
        onComplete
      )}
      {@render Choice(
        ArchiveRestore,
        m.onboarding_import_local(),
        m.onboarding_import_local_caption(),
        () => void openArchive()
      )}
      {#if isCloudBackupAvailable()}
        {@render Choice(
          CloudDownload,
          m.onboarding_import_drive(),
          m.onboarding_import_drive_caption(),
          () => (view = 'drive')
        )}
      {/if}
    </div>
  {:else if view === 'archive'}
    <ImportWizard {importer} onFinish={handleImportFinished} />
  {:else if view === 'drive'}
    <DriveRestore onRestored={() => void handleRestored()} />
  {:else}
    <div class="flex items-start gap-3" role="status">
      <CircleCheck size={32} class="shrink-0 text-primary" aria-hidden="true" />
      <div>
        <p class="font-semibold">{m.cloud_backup_restore_success()}</p>
        <p class="text-sm text-muted-foreground">{m.onboarding_restored_hint()}</p>
      </div>
    </div>
  {/if}

  <!-- The preview has its own way out, and what is done cannot be undone from here -->
  {#if view !== 'restored' && !importer.preview && !importer.result}
    <div class="border-t border-border pt-4">
      <Button variant="ghost" onclick={() => void handleBack()} disabled={busy}>
        {m.onboarding_back()}
      </Button>
    </div>
  {/if}
</div>
