<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as Select from '#lib/components/ui/select/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    COLLECTION_SORT_KEYS,
    collectionSortLabel,
    type CollectionSort,
    type CollectionSortKey
  } from '../utils/collection-sort';

  interface Props {
    sort: CollectionSort | null;
    /** Null goes back to the order in which the models were recorded */
    onSort: (key: CollectionSortKey | null) => void;
    onReverse: () => void;
  }

  const { sort, onSort, onReverse }: Props = $props();

  const DEFAULT = 'default';

  const label = $derived(sort ? collectionSortLabel(sort.key) : m.collection_sort_default());
  const reverseLabel = $derived(
    sort?.descending ? m.collection_sort_descending() : m.collection_sort_ascending()
  );
</script>

<div class="flex min-w-0 items-center gap-1">
  <Select.Root
    type="single"
    value={sort?.key ?? DEFAULT}
    onValueChange={(value) => onSort(value === DEFAULT ? null : (value as CollectionSortKey))}
  >
    <Select.Trigger
      class="h-11 min-w-0 md:h-9"
      aria-label={m.collection_sort_aria({ current: label })}
    >
      <span class="truncate">{label}</span>
    </Select.Trigger>
    <Select.Content>
      <Select.Item value={DEFAULT} label={m.collection_sort_default()}>
        {m.collection_sort_default()}
      </Select.Item>
      {#each COLLECTION_SORT_KEYS as key (key)}
        {const text = $derived(collectionSortLabel(key))}
        <Select.Item value={key} label={text}>{text}</Select.Item>
      {/each}
    </Select.Content>
  </Select.Root>
  {#if sort}
    <Button
      variant="ghost"
      size="icon"
      class="size-11 shrink-0 md:size-9"
      aria-label={reverseLabel}
      title={reverseLabel}
      onclick={onReverse}
    >
      {#if sort.descending}
        <ArrowDown aria-hidden="true" />
      {:else}
        <ArrowUp aria-hidden="true" />
      {/if}
    </Button>
  {/if}
</div>
