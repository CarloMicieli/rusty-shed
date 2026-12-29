<script lang="ts">
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { favouritesFirst } from '#lib/utils/favourite-options.ts';
  import type { LibraryEntityRow } from '#lib/features/settings/library-types.ts';

  interface Props {
    open: boolean;
    sourceName: string;
    sourceId: string;
    options: LibraryEntityRow[];
    /** Only shown when there are favourites */
    headings: { favourites: string; others: string };
    targetId: string | null;
    merging?: boolean;
    onTargetChange: (targetId: string) => void;
    onOpenChange: (next: boolean) => void;
    onConfirm: () => void;
  }

  let {
    open,
    sourceName,
    sourceId,
    options,
    headings,
    targetId,
    merging = false,
    onTargetChange,
    onOpenChange,
    onConfirm
  }: Props = $props();

  const targets = $derived(favouritesFirst(options.filter(({ id }) => id !== sourceId)));
  const canConfirm = $derived(targetId !== null && targetId.length > 0);
</script>

{#snippet targetOptions(rows: LibraryEntityRow[])}
  {#each rows as row (row.id)}
    <option value={row.id}>{row.name}</option>
  {/each}
{/snippet}

<AlertDialog.Root {open} {onOpenChange}>
  <AlertDialog.Content
    onEscapeKeydown={(event) => {
      if (merging) {
        event.preventDefault();
      }
    }}
  >
    <AlertDialog.Header>
      <AlertDialog.Title>{m.settings_library_merge_title()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.settings_library_merge_source_message({ name: sourceName })}
      </AlertDialog.Description>
    </AlertDialog.Header>

    <div class="space-y-2">
      <label class="text-xs text-muted-foreground" for="merge-target-select">
        {m.settings_library_merge_target_label()}
      </label>
      <select
        id="merge-target-select"
        class="w-full rounded-sm border border-border bg-background px-2 py-1 text-sm"
        value={targetId ?? ''}
        onchange={(event) => {
          const value = (event.currentTarget as HTMLSelectElement).value;
          if (value) {
            onTargetChange(value);
          }
        }}
      >
        <option value="">{m.settings_library_merge_target_placeholder()}</option>
        {#if targets.favourites.length > 0}
          <optgroup label={headings.favourites}>
            {@render targetOptions(targets.favourites)}
          </optgroup>
          <optgroup label={headings.others}>
            {@render targetOptions(targets.others)}
          </optgroup>
        {:else}
          {@render targetOptions(targets.others)}
        {/if}
      </select>
      {#if !canConfirm}
        <p class="text-xs text-muted-foreground">{m.settings_library_merge_target_required()}</p>
      {/if}
    </div>

    <AlertDialog.Footer>
      <AlertDialog.Cancel disabled={merging}>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={onConfirm} disabled={!canConfirm || merging}>
        {m.settings_library_merge_action()}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
