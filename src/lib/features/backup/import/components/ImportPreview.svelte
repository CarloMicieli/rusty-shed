<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import type { ImportMode, ImportPreviewResponse } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import ChoiceGroup from '#lib/components/ChoiceGroup.svelte';
  import { totalRecords } from '../utils/record-counts';
  import ImportDuplicateDetails from './ImportDuplicateDetails.svelte';
  import ImportIssueList from './ImportIssueList.svelte';
  import ImportWarnings from './ImportWarnings.svelte';
  import RecordCountCard from './RecordCountCard.svelte';
  import ReplaceConfirmDialog from './ReplaceConfirmDialog.svelte';

  interface Props {
    preview: ImportPreviewResponse;
    onConfirm?: (mode: ImportMode) => Promise<void>;
    onCancel?: () => void;
    loading?: boolean;
  }

  const {
    preview,
    onConfirm = async () => {},
    onCancel = () => {},
    loading = false
  }: Props = $props();

  const MODES = [
    { value: 'merge', label: m.import_mode_merge(), helper: m.import_mode_merge_hint() },
    { value: 'replace', label: m.import_mode_replace(), helper: m.import_mode_replace_hint() }
  ] as const;

  const hasData = $derived(totalRecords(preview.currentRecords) > 0);
  let chosen = $state<ImportMode | null>(null);
  /** Without data there is nothing to choose */
  const mode = $derived(hasData ? chosen : 'merge');
  let isReplaceOpen = $state(false);

  function handleImport() {
    if (mode === 'replace') isReplaceOpen = true;
    else if (mode) void onConfirm(mode);
  }

  const errors = $derived(
    preview.errors.map(({ message, path }) => ({
      message,
      detail: path ? m.import_report_error_at({ path }) : null
    }))
  );
</script>

<div class="space-y-4">
  <div>
    <h2 class="text-xl font-semibold">{m['import.preview.title']()}</h2>
    <p class="text-sm text-muted-foreground">{m.import_preview_subtitle()}</p>
  </div>

  <ImportIssueList
    kind="error"
    title={m.import_report_validation_errors_title()}
    subtitle={m.import_report_validation_errors_subtitle()}
    issues={errors}
  />

  {#if hasData && preview.canImport}
    <ChoiceGroup
      label={m.import_mode_label()}
      name="import-mode"
      value={chosen}
      options={MODES}
      onSelect={(value) => (chosen = value)}
      disabled={loading}
      class="sm:grid-cols-2"
    />
  {/if}

  <div class="grid items-start gap-4 sm:grid-cols-2">
    {#if mode === 'replace'}
      <RecordCountCard
        title={m.import_archive_records_heading()}
        counts={preview.totalRecords}
        highlighted
      />
      <RecordCountCard
        title={m.import_deleted_records_heading()}
        hint={m.import_deleted_records_hint()}
        counts={preview.currentRecords}
      />
    {:else}
      <RecordCountCard
        title={m.import_new_records_heading()}
        counts={preview.newRecords}
        highlighted
      />
      {#if totalRecords(preview.duplicateRecords) > 0}
        <RecordCountCard
          title={m.import_duplicate_records_heading()}
          hint={m.import_duplicate_records_hint()}
          counts={preview.duplicateRecords}
        />
      {/if}
    {/if}
  </div>

  {#if mode !== 'replace'}
    <ImportDuplicateDetails details={preview.duplicateDetails} />
  {/if}

  <ImportWarnings warnings={preview.warnings} />

  <div class="flex flex-col-reverse gap-3 border-t border-border pt-4 sm:flex-row sm:justify-end">
    <Button variant="outline" onclick={onCancel} disabled={loading} type="button">
      {m.common_cancel()}
    </Button>
    <Button
      variant={mode === 'replace' ? 'destructive' : 'default'}
      onclick={handleImport}
      disabled={!preview.canImport || !mode || loading}
      type="button"
    >
      {#if loading}
        {m['import.progress.importing']()}
      {:else if mode === 'replace'}
        {m.import_replace_button()}
      {:else}
        {m['import.confirm.button']()}
      {/if}
    </Button>
  </div>
</div>

<ReplaceConfirmDialog
  bind:open={isReplaceOpen}
  {preview}
  onConfirm={() => void onConfirm('replace')}
/>
