<script lang="ts">
  import Heart from '@lucide/svelte/icons/heart';
  import Merge from '@lucide/svelte/icons/merge';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { LibraryEntityRow } from '#lib/features/settings/library-types.ts';

  interface Props {
    row: LibraryEntityRow;
    onEdit: (row: LibraryEntityRow) => void;
    onDelete: (row: LibraryEntityRow) => void;
    onMerge: (row: LibraryEntityRow) => void;
    onToggleFavourite: (row: LibraryEntityRow) => void;
    editDisabled?: boolean;
    deleteDisabled?: boolean;
    mergeDisabled?: boolean;
  }

  let {
    row,
    onEdit,
    onDelete,
    onMerge,
    onToggleFavourite,
    editDisabled = false,
    deleteDisabled = false,
    mergeDisabled = false
  }: Props = $props();

  const actions = $derived([
    {
      label: m.settings_library_edit_row({ name: row.name }),
      icon: Pencil,
      disabled: editDisabled,
      run: onEdit
    },
    ...(row.isMergeable === false
      ? []
      : [
          {
            label: m.settings_library_merge_row({ name: row.name }),
            icon: Merge,
            disabled: mergeDisabled,
            run: onMerge
          }
        ]),
    {
      label: m.settings_library_delete_row({ name: row.name }),
      icon: Trash2,
      disabled: deleteDisabled,
      run: onDelete
    }
  ]);
</script>

<div
  class="flex shrink-0 justify-end"
  role="group"
  aria-label={m.settings_library_row_actions({ name: row.name })}
>
  {#if row.isFavourite !== undefined}
    {const label = $derived(
      row.isFavourite
        ? m.settings_library_favourite_remove({ name: row.name })
        : m.settings_library_favourite_add({ name: row.name })
    )}
    <Button
      variant="ghost"
      size="icon"
      class={row.isFavourite ? 'text-primary' : 'text-muted-foreground'}
      aria-label={label}
      title={label}
      onclick={() => onToggleFavourite(row)}
    >
      <Heart class={row.isFavourite ? 'fill-current' : ''} aria-hidden="true" />
    </Button>
  {/if}
  {#each actions as { label, icon: Icon, disabled, run } (label)}
    <Button
      variant="ghost"
      size="icon"
      class="text-muted-foreground"
      aria-label={label}
      title={label}
      {disabled}
      onclick={() => run(row)}
    >
      <Icon aria-hidden="true" />
    </Button>
  {/each}
</div>
