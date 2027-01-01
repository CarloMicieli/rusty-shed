/** One thing that can be chosen in a filter */
export interface FilterOption {
  value: string;
  label: string;
  /** What to call it on its own, away from the title of its group */
  chip?: string;
  count?: number;
  selected: boolean;
  onSelect: () => void;
}

/** A filter with its options; any number of them can be selected */
export interface FilterGroup {
  id: string;
  title: string;
  options: FilterOption[];
}
