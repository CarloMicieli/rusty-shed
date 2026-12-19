<script lang="ts" module>
  import type { FilterState, StatusFilter } from '$lib/features/collection/CollectionState.svelte';

  export interface FilterGroupsProps {
    filters: FilterState;
    availableScales: { id: string; display: string }[];
    availableCompanies: string[];
    availableCategories: string[];
    availableEpochs: string[];
    /** Larger targets and text for touch screens */
    touch?: boolean;
    onToggleScale?: (scale: string) => void;
    onToggleCompany?: (company: string) => void;
    onToggleCategory?: (category: string) => void;
    onToggleEpoch?: (epoch: string) => void;
    onSetStatus?: (status: StatusFilter) => void;
  }
</script>

<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';
  import { categoryLabel } from '$lib/utils/enum-options';
  import type { Category } from '$lib/bindings';

  interface Option {
    value: string;
    label: string;
    selected: boolean;
    onSelect: () => void;
  }

  const {
    filters,
    availableScales,
    availableCompanies,
    availableCategories,
    availableEpochs,
    touch = false,
    onToggleScale,
    onToggleCompany,
    onToggleCategory,
    onToggleEpoch,
    onSetStatus
  }: FilterGroupsProps = $props();

  const uid = $props.id();

  const statuses: { value: StatusFilter; label: () => string }[] = [
    { value: 'active', label: () => m.collection_filter_status_active() },
    { value: 'preordered', label: () => m.collection_filter_status_preordered() },
    { value: 'sold', label: () => m.collection_filter_status_sold() },
    { value: 'all', label: () => m.collection_filter_status_all() }
  ];

  const groups = $derived<{ id: string; title: string; options: Option[] }[]>(
    [
      {
        id: 'status',
        title: m.collection_filter_status(),
        options: statuses.map((s) => ({
          value: s.value,
          label: s.label(),
          selected: filters.status === s.value,
          onSelect: () => onSetStatus?.(s.value)
        }))
      },
      {
        id: 'scales',
        title: m.controlpanel_section_scales(),
        options: availableScales.map((s) => ({
          value: s.id,
          label: s.display,
          selected: filters.scales.has(s.id),
          onSelect: () => onToggleScale?.(s.id)
        }))
      },
      {
        id: 'companies',
        title: m.controlpanel_section_companies(),
        options: availableCompanies.map((c) => ({
          value: c,
          label: c,
          selected: filters.companies.has(c),
          onSelect: () => onToggleCompany?.(c)
        }))
      },
      {
        id: 'categories',
        title: m.controlpanel_section_categories(),
        options: availableCategories.map((c) => ({
          value: c,
          label: categoryLabel(c as Category),
          selected: filters.categories.has(c),
          onSelect: () => onToggleCategory?.(c)
        }))
      },
      {
        id: 'epochs',
        title: m.controlpanel_section_epochs(),
        options: availableEpochs.map((e) => ({
          value: e,
          label: e,
          selected: filters.epochs.has(e),
          onSelect: () => onToggleEpoch?.(e)
        }))
      }
    ].filter((group) => group.options.length > 0)
  );
</script>

{#each groups as group (group.id)}
  <section
    role="group"
    aria-labelledby="{uid}-{group.id}"
    class={touch ? 'py-3' : 'border-b border-layout-border px-4 py-3 last:border-b-0'}
  >
    <p
      id="{uid}-{group.id}"
      class={['mb-2 font-medium', touch ? 'text-base' : 'text-xs text-muted-foreground']}
    >
      {group.title}
    </p>
    <div class="flex flex-wrap {touch ? 'gap-2' : 'gap-1.5'}">
      {#each group.options as option (option.value)}
        <button
          type="button"
          aria-pressed={option.selected}
          class={[
            'cursor-pointer rounded-full border transition-colors',
            touch ? 'min-h-11 px-4 text-sm' : 'px-2.5 py-0.5 text-xs',
            option.selected
              ? 'border-primary bg-primary/15 font-medium text-[color:var(--primary-text,var(--primary))]'
              : 'border-border text-muted-foreground hover:text-foreground'
          ]}
          onclick={option.onSelect}
        >
          {option.label}
        </button>
      {/each}
    </div>
  </section>
{/each}
