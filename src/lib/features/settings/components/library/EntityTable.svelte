<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow
  } from '#lib/components/ui/table/index.ts';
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

  const hasStatus = $derived(rows.some(({ isReadOnly }) => !isReadOnly));
</script>

<div class="overflow-hidden rounded-lg border border-border bg-card">
  <Table>
    <TableHeader>
      <TableRow class="border-border hover:bg-transparent">
        <TableHead class="px-4 text-muted-foreground">
          {m.settings_library_column_name()}
        </TableHead>
        <TableHead class="px-4 text-muted-foreground">
          {m.settings_library_column_country()}
        </TableHead>
        {#if hasStatus}
          <TableHead class="px-4 text-muted-foreground">
            {m.settings_library_column_status()}
          </TableHead>
        {/if}
        <TableHead class="px-4 text-right text-muted-foreground">
          {m.settings_library_column_actions()}
        </TableHead>
      </TableRow>
    </TableHeader>
    <TableBody>
      {#each rows as row (row.id)}
        {const badge = $derived(deriveEntityStatusBadge(row.isSystemSeeded, row.usageCount))}
        <TableRow class="border-border">
          <TableCell class="px-4 py-1">
            <p class="truncate font-medium">{row.name}</p>
          </TableCell>
          <TableCell class="px-4 py-1">
            <span class="text-muted-foreground">{row.countryCode ?? '–'}</span>
          </TableCell>
          {#if hasStatus}
            <TableCell class="px-4 py-1">
              <EntityStatusBadge {badge} />
            </TableCell>
          {/if}
          <TableCell class="px-4 py-1 text-right">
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
          </TableCell>
        </TableRow>
      {/each}
    </TableBody>
  </Table>
</div>
