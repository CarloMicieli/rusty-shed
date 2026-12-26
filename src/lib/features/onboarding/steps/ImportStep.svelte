<script lang="ts">
  /** How the collection begins: empty, from an archive, or from a Google Drive backup. */
  import ArchiveRestore from '@lucide/svelte/icons/archive-restore';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import CloudDownload from '@lucide/svelte/icons/cloud-download';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { ImportWizard } from '#lib/features/backup/import/index.ts';
  import { createImportController } from '#lib/features/backup/import/import.controller.svelte.ts';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { isMobilePlatform } from '#lib/platform.ts';
  import { safeInvoke } from '#lib/services/index.ts';
  import { getToastMessage } from '#lib/services/errors.ts';
  import DriveRestore from '../components/DriveRestore.svelte';

  interface Props {
    onBack: () => void;
    onComplete: () => void;
  }

  const { onBack, onComplete }: Props = $props();

  const importController = createImportController();

  let view = $state<'choice' | 'archive' | 'drive' | 'restored'>('choice');
  let preparing = $state(false);
  let error = $state<string | null>(null);

  const busy = $derived(preparing || importController.isLoading);

  async function openArchive() {
    preparing = true;
    error = null;
    // The app creates its tables after the welcome, but an import needs them now
    const result = await safeInvoke<void>('init_database');
    preparing = false;
    if (result.ok) view = 'archive';
    else error = getToastMessage(result.error);
  }

  async function handleRestored() {
    // The restore closed the database, which opens again when the app restarts by itself
    view = 'restored';
    try {
      await settingsState.markOnboardingCompleted();
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    }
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
    if (importController.sessionId) await importController.cancelSession();
    importController.reset();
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
  {#if error}
    <p
      class="rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm break-words"
      role="alert"
    >
      {error}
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
      <!-- Google Drive backup works only on desktop -->
      {#if !isMobilePlatform()}
        {@render Choice(
          CloudDownload,
          m.onboarding_import_drive(),
          m.onboarding_import_drive_caption(),
          () => (view = 'drive')
        )}
      {/if}
    </div>
  {:else if view === 'archive'}
    <ImportWizard controller={importController} onFinish={handleImportFinished} />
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
  {#if view !== 'restored' && !importController.preview && !importController.result}
    <div class="border-t border-border pt-4">
      <Button variant="ghost" onclick={() => void handleBack()} disabled={busy}>
        {m.onboarding_back()}
      </Button>
    </div>
  {/if}
</div>
