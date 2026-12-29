<script lang="ts">
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import CircleX from '@lucide/svelte/icons/circle-x';
  import type { ImportResultResponse } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { describeIssue } from '../utils/import-issues';
  import { totalRecords } from '../utils/record-counts';
  import ImportIssueList from './ImportIssueList.svelte';
  import ImportWarnings from './ImportWarnings.svelte';
  import RecordCountCard from './RecordCountCard.svelte';

  interface Props {
    result: ImportResultResponse;
    onClose?: () => void;
  }

  const { result, onClose = () => {} }: Props = $props();

  const isSuccess = $derived(
    result.status === 'success' || result.status === 'successWithWarnings'
  );
  const Icon = $derived(isSuccess ? CircleCheck : CircleX);
  const duration = $derived(
    new Intl.NumberFormat(regionalManager.locale, {
      style: 'unit',
      unit: 'second',
      maximumFractionDigits: 1
    }).format(Number(result.durationMs) / 1000)
  );
  const issues = $derived(result.issues.map(describeIssue));
  const imageFailures = $derived(
    result.imagesFailed.map(({ filename, reason }) => ({ message: filename, detail: reason }))
  );
</script>

<div class="space-y-4">
  <div class="flex items-center gap-3" role="status">
    <Icon
      size={32}
      aria-hidden="true"
      class={isSuccess ? 'shrink-0 text-primary' : 'shrink-0 text-destructive'}
    />
    <div>
      <h2 class="text-xl font-semibold">
        {isSuccess ? m.import_report_title_complete() : m.import_report_title_failed()}
      </h2>
      <p class="text-sm text-muted-foreground">{m.import_report_completed_in({ duration })}</p>
    </div>
  </div>

  {#if result.safetyCopy}
    <section class="rounded-lg border border-border bg-card p-4 text-sm">
      <h3 class="font-medium">{m.import_report_safety_copy_title()}</h3>
      <p class="text-muted-foreground">{m.import_report_safety_copy_hint()}</p>
      <p class="mt-2 break-all select-text">{result.safetyCopy}</p>
    </section>
  {/if}

  <ImportIssueList
    kind="error"
    title={m.import_report_issues_title()}
    subtitle={m.import_report_issues_subtitle()}
    {issues}
  />

  <div class="grid items-start gap-4 sm:grid-cols-2">
    <RecordCountCard title={m.import_report_added_title()} counts={result.added} highlighted />
    {#if totalRecords(result.skipped) > 0}
      <RecordCountCard title={m.import_report_skipped_title()} counts={result.skipped} />
    {/if}
  </div>

  {#if result.imagesImported > 0 || imageFailures.length > 0}
    <p class="flex justify-between gap-4 rounded-lg border border-border bg-card p-4 text-sm">
      <span class="text-muted-foreground">{m.import_report_images_title()}</span>
      <span class="tabular-nums">{result.imagesImported}</span>
    </p>
  {/if}

  <ImportIssueList
    kind="error"
    title={m.import_report_image_failures_title()}
    issues={imageFailures}
  />
  <ImportWarnings warnings={result.warnings} />

  <div class="flex border-t border-border pt-4 sm:justify-end">
    <Button class="flex-1 sm:flex-none" onclick={onClose} type="button">{m.common_close()}</Button>
  </div>
</div>
