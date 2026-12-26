<script lang="ts" generics="T extends PrototypeView | LiveryView">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { LiveryView, PrototypeView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import * as m from '#lib/paraglide/messages.js';

  interface Column {
    title: string;
    /** When the table is wide enough to show it; always when missing */
    class?: string;
    value: (item: T) => string | null;
  }

  interface Props {
    items: T[];
    /** Accessible name of the table */
    label: string;
    nameTitle: string;
    name: (item: T) => string;
    /** The line below the name, for what the columns have no room for */
    subtitle: (item: T) => string;
    columns: Column[];
    onEdit: (item: T) => void;
    onDelete: (item: T) => void;
  }

  const { items, label, nameTitle, name, subtitle, columns, onEdit, onDelete }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';

  function usage({ usageCount }: T): string {
    if (usageCount === 0) return m.prototypes_usage_none();
    if (usageCount === 1) return m.prototypes_usage_count_single({ count: usageCount });
    return m.prototypes_usage_count({ count: usageCount });
  }

  function actionsFor(item: T) {
    const edit = { label: m.prototypes_action_edit(), icon: Pencil, onSelect: () => onEdit(item) };
    // What comes with the app, or is in use, can't be deleted
    if (!item.isCustom || item.usageCount > 0) return [edit];
    return [
      edit,
      {
        label: m.common_delete(),
        icon: Trash2,
        destructive: true,
        onSelect: () => onDelete(item)
      }
    ];
  }
</script>

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm" aria-label={label}>
    <thead>
      <tr>
        <th scope="col" class={headClass}>{nameTitle}</th>
        {#each columns as column (column.title)}
          <th scope="col" class={[headClass, column.class]}>{column.title}</th>
        {/each}
        <th scope="col" class={[headClass, 'hidden @lg:table-cell']}>{m.prototypes_usage()}</th>
        <th scope="col" class={[headClass, 'w-16']}>
          <span class="sr-only">{m.prototypes_actions()}</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {#each items as item (item.id)}
        <tr class="hover:bg-muted/50">
          <th scope="row" class={[cellClass, 'text-left font-normal wrap-anywhere']}>
            <button
              type="button"
              class="min-h-11 cursor-pointer rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-0"
              onclick={() => onEdit(item)}
            >
              <span class="text-base font-medium text-foreground">{name(item)}</span>
              <span class="block text-muted-foreground">{subtitle(item)}</span>
            </button>
          </th>
          {#each columns as column (column.title)}
            <td class={[cellClass, column.class]}>{column.value(item) ?? '—'}</td>
          {/each}
          <td class={[cellClass, 'hidden whitespace-nowrap tabular-nums @lg:table-cell']}>
            {usage(item)}
          </td>
          <td class={[cellClass, 'text-right']}>
            <ActionMenu label="{m.prototypes_actions()}: {name(item)}" actions={actionsFor(item)} />
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
