<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import { deriveEntityStatusBadge } from '../../utils/entity-status-badge';
  import type { LibraryEntityRow } from '#lib/features/settings/library-types.ts';
  import EntityStatusBadge from './EntityStatusBadge.svelte';
  import EntityRowActions from './EntityRowActions.svelte';

  interface Props {
    rows: LibraryEntityRow[];
    onEdit: (row: LibraryEntityRow) => void;
    onDelete: (row: LibraryEntityRow) => void;
    onMerge: (row: LibraryEntityRow) => void;
    onToggleFavourite: (row: LibraryEntityRow) => void;
  }

  let { rows, onEdit, onDelete, onMerge, onToggleFavourite }: Props = $props();
</script>

<ul
  class="divide-y divide-border rounded-lg border border-border bg-card"
  aria-label={m.settings_library_title()}
>
  {#each rows as row (row.id)}
    {const badge = $derived(deriveEntityStatusBadge(row.isSystemSeeded, row.usageCount))}
    <li class="py-2 pr-1 pl-4">
      <div class="flex items-center justify-between gap-2">
        <div class="min-w-0 flex-1">
          <p class="truncate font-medium">{row.name}</p>
          {#if row.countryCode}
            <p class="text-sm text-muted-foreground">{row.countryCode}</p>
          {/if}
          {#if !row.isReadOnly}
            <div class="mt-1">
              <EntityStatusBadge {badge} />
            </div>
          {/if}
        </div>
        <EntityRowActions
          {row}
          {onEdit}
          {onDelete}
          {onMerge}
          {onToggleFavourite}
          editDisabled={badge.kind === 'protected'}
          deleteDisabled={badge.kind === 'protected' || badge.kind === 'in-use'}
          mergeDisabled={badge.kind === 'protected'}
        />
      </div>
    </li>
  {/each}
</ul>
