import * as m from '$lib/paraglide/messages.js';
import { categoryLabel } from '$lib/utils/enum-options';
import type { Category } from '$lib/bindings';
import type { FilterState, StatusFilter } from '$lib/features/collection/CollectionState.svelte';

export interface FilterGroupsProps {
  filters: FilterState;
  availableScales: { id: string; display: string }[];
  availableCompanies: string[];
  availableCategories: string[];
  availableEpochs: string[];
  /** Models each status would show, given the other filters */
  statusCounts?: Record<StatusFilter, number>;
  /** Models in each category, given the other filters */
  categoryCounts?: Record<string, number>;
  onToggleScale?: (scale: string) => void;
  onToggleCompany?: (company: string) => void;
  onToggleCategory?: (category: string) => void;
  onToggleEpoch?: (epoch: string) => void;
  onSetStatus?: (status: StatusFilter) => void;
}

export interface FilterOption {
  value: string;
  label: string;
  count?: number;
  selected: boolean;
  onSelect: () => void;
}

export interface FilterGroup {
  id: 'status' | 'scales' | 'companies' | 'categories' | 'epochs';
  title: string;
  /** Exactly one option is always selected */
  single?: boolean;
  options: FilterOption[];
}

const STATUSES: { value: StatusFilter; label: () => string }[] = [
  { value: 'active', label: () => m.collection_filter_status_active() },
  { value: 'preordered', label: () => m.collection_filter_status_preordered() },
  { value: 'sold', label: () => m.collection_filter_status_sold() },
  { value: 'all', label: () => m.collection_filter_status_all() }
];

/** The filters every collection layout offers, leaving out groups with nothing to choose. */
export function buildFilterGroups(props: FilterGroupsProps): FilterGroup[] {
  const { filters } = props;

  const groups: FilterGroup[] = [
    {
      id: 'status',
      title: m.collection_filter_status(),
      single: true,
      options: STATUSES.map((s) => ({
        value: s.value,
        label: s.label(),
        count: props.statusCounts?.[s.value],
        selected: filters.status === s.value,
        onSelect: () => props.onSetStatus?.(s.value)
      }))
    },
    {
      id: 'scales',
      title: m.controlpanel_section_scales(),
      options: props.availableScales.map((s) => ({
        value: s.id,
        label: s.display,
        selected: filters.scales.has(s.id),
        onSelect: () => props.onToggleScale?.(s.id)
      }))
    },
    {
      id: 'companies',
      title: m.controlpanel_section_companies(),
      options: props.availableCompanies.map((c) => ({
        value: c,
        label: c,
        selected: filters.companies.has(c),
        onSelect: () => props.onToggleCompany?.(c)
      }))
    },
    {
      id: 'categories',
      title: m.controlpanel_section_categories(),
      options: props.availableCategories.map((c) => ({
        value: c,
        label: categoryLabel(c as Category),
        count: props.categoryCounts ? (props.categoryCounts[c] ?? 0) : undefined,
        selected: filters.categories.has(c),
        onSelect: () => props.onToggleCategory?.(c)
      }))
    },
    {
      id: 'epochs',
      title: m.controlpanel_section_epochs(),
      options: props.availableEpochs.map((e) => ({
        value: e,
        label: e,
        selected: filters.epochs.has(e),
        onSelect: () => props.onToggleEpoch?.(e)
      }))
    }
  ];

  return groups.filter((group) => group.options.length > 0);
}
