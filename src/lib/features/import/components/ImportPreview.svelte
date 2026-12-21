<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';
  import type { ImportPreviewResponse } from '$lib/bindings';
  import { Button } from '$lib/components/ui/button';
  import { totalRecords } from '../utils/record-counts';
  import ImportDuplicateDetails from './ImportDuplicateDetails.svelte';
  import ImportIssueList from './ImportIssueList.svelte';
  import RecordCountCard from './RecordCountCard.svelte';

  interface Props {
    preview: ImportPreviewResponse;
    onConfirm?: () => Promise<void>;
    onCancel?: () => void;
    loading?: boolean;
  }

  const {
    preview,
    onConfirm = async () => {},
    onCancel = () => {},
    loading = false
  }: Props = $props();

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

  <div class="grid items-start gap-4 sm:grid-cols-2">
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
  </div>

  <ImportDuplicateDetails details={preview.duplicateDetails} />

  <ImportIssueList
    kind="warning"
    title={m.import_report_warnings_title()}
    issues={preview.warnings}
  />

  <div class="flex flex-col-reverse gap-3 border-t border-border pt-4 sm:flex-row sm:justify-end">
    <Button variant="outline" onclick={onCancel} disabled={loading} type="button">
      {m.common_cancel()}
    </Button>
    <Button onclick={onConfirm} disabled={!preview.canImport || loading} type="button">
      {loading ? m['import.progress.importing']() : m['import.confirm.button']()}
    </Button>
  </div>
</div>
