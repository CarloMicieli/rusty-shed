<script lang="ts">
  import { Checkbox, Input } from '#lib/components/index.ts';
  import * as Select from '#lib/components/ui/select/index.ts';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { getPublicationsContext } from '../PublicationsState.svelte';
  import type { PublicationSort, StatusFilter, TypeFilter } from '../utils/publications';

  const publications = getPublicationsContext();

  const types: { value: TypeFilter; label: string }[] = [
    { value: 'ALL', label: m.publications_type_all() },
    { value: 'BOOK', label: m.publications_type_books() },
    { value: 'MAGAZINE', label: m.publications_type_magazines() }
  ];
  const statuses: { value: StatusFilter; label: string }[] = [
    { value: 'ALL', label: m.publications_status_all() },
    { value: 'OWNED', label: m.publications_status_owned() },
    { value: 'WANTED', label: m.publications_status_wanted() },
    { value: 'NONE', label: m.publications_status_none() }
  ];
  const sorts: { value: PublicationSort; label: string }[] = [
    { value: 'TITLE', label: m.publications_sort_title() },
    { value: 'NEWEST', label: m.publications_sort_newest() },
    { value: 'OLDEST', label: m.publications_sort_oldest() },
    { value: 'ACQUIRED', label: m.publications_sort_acquired() }
  ];

  const sortLabel = $derived(sorts.find(({ value }) => value === publications.sort)?.label);
</script>

<div class="space-y-3">
  <Input
    type="search"
    class="h-11 w-full md:h-9 md:max-w-xl"
    aria-label={m.publications_search()}
    placeholder={m.publications_search()}
    bind:value={publications.query}
  />
  <div class="flex flex-wrap items-center gap-x-6 gap-y-3">
    <div class="flex flex-wrap gap-2" role="group" aria-label={m.publications_type()}>
      {#each types as { value, label } (value)}
        <FilterChip
          option={{
            label,
            selected: publications.type === value,
            onSelect: () => (publications.type = value)
          }}
        />
      {/each}
    </div>
    <div class="flex flex-wrap gap-2" role="group" aria-label={m.publications_status()}>
      {#each statuses as { value, label } (value)}
        <FilterChip
          option={{
            label,
            selected: publications.status === value,
            onSelect: () => (publications.status = value)
          }}
        />
      {/each}
    </div>
    <div class="flex flex-wrap items-center gap-x-6 gap-y-3 md:ml-auto">
      {#if publications.series.length > 0}
        <label class="flex min-h-11 cursor-pointer items-center gap-2 text-sm md:min-h-9">
          <Checkbox bind:checked={publications.bySeries} />
          {m.publications_group_by_series()}
        </label>
      {/if}
      <Select.Root
        type="single"
        value={publications.sort}
        onValueChange={(value) => (publications.sort = value as PublicationSort)}
      >
        <Select.Trigger class="h-11 md:h-9" aria-label={m.publications_sort()}>
          {sortLabel}
        </Select.Trigger>
        <Select.Content>
          {#each sorts as { value, label } (value)}
            <Select.Item {value} {label}>{label}</Select.Item>
          {/each}
        </Select.Content>
      </Select.Root>
    </div>
  </div>
</div>
