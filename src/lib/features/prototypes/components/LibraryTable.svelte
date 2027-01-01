<script lang="ts" generics="T extends PrototypeView | LiveryView">
  import type { Snippet } from 'svelte';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { LiveryView, PrototypeView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import SortHeader from '#lib/components/SortHeader.svelte';
  import * as m from '#lib/paraglide/messages.js';

  import { sortedBy, toggledSort, type Sort } from '#lib/utils/sorting.ts';

  interface Column {
    /** What the table is sorted by when its header is pressed */
    key: string;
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
    /** Shown before the name */
    picture?: Snippet<[T]>;
    columns: Column[];
    /** The column in use; the items keep their own order until one is chosen */
    sort: Sort<string> | null;
    onEdit: (item: T) => void;
    onDelete: (item: T) => void;
  }

  let {
    items,
    label,
    nameTitle,
    name,
    picture,
    columns,
    sort = $bindable(),
    onEdit,
    onDelete
  }: Props = $props();

  const company = (item: T) => item.railwayCompanyName;

  const sorted = $derived.by(() => {
    if (!sort) return items;
    const { key, descending } = sort;
    return sortedBy(items, descending, (item) => sortValue(item, key), name);
  });

  function sortValue(item: T, key: string): string | number | null {
    if (key === 'name') return name(item);
    if (key === 'company') return company(item);
    if (key === 'usage') return item.usageCount;
    return columns.find((column) => column.key === key)?.value(item) ?? null;
  }

  const onSort = (key: string) => (sort = toggledSort(sort, key));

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
        <SortHeader key="name" label={nameTitle} {sort} {onSort} />
        <SortHeader
          key="company"
          label={m.depot_company()}
          {sort}
          {onSort}
          class="hidden @lg:table-cell"
        />
        {#each columns as column (column.key)}
          <SortHeader key={column.key} label={column.title} {sort} {onSort} class={column.class} />
        {/each}
        <SortHeader
          key="usage"
          label={m.prototypes_usage()}
          {sort}
          {onSort}
          class="hidden @lg:table-cell"
        />
        <th scope="col" class={[headClass, 'w-16']}>
          <span class="sr-only">{m.prototypes_actions()}</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {#each sorted as item (item.id)}
        <tr class="hover:bg-muted/50">
          <th scope="row" class={[cellClass, 'text-left font-normal wrap-anywhere']}>
            <button
              type="button"
              class="flex min-h-11 w-full cursor-pointer items-center gap-3 rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-0"
              onclick={() => onEdit(item)}
            >
              {@render picture?.(item)}
              <span class="min-w-0">
                <span class="text-base font-medium text-foreground">{name(item)}</span>
                <!-- It has its own column when there is room for it -->
                <span class="block text-muted-foreground @lg:hidden">{company(item)}</span>
              </span>
            </button>
          </th>
          <td class={[cellClass, 'hidden @lg:table-cell']}>{company(item)}</td>
          {#each columns as column (column.key)}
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
