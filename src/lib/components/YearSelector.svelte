<script lang="ts">
  import * as Select from '#lib/components/ui/select/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { YearChoices } from '#lib/utils/year-choices.ts';

  interface Props {
    years: YearChoices;
    selected: number;
    onSelect: (year: number) => void;
  }

  const { years, selected, onSelect }: Props = $props();

  /** The selected year when it is one of the older ones, which have no button */
  const olderYear = $derived(selected < years.recent[years.recent.length - 1] ? selected : null);

  const yearClass =
    'h-11 shrink-0 cursor-pointer rounded-md border px-3 text-sm tabular-nums transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring md:h-9';
  const yearStateClass = (isActive: boolean) =>
    isActive
      ? 'border-primary bg-primary/15 font-medium text-foreground'
      : 'border-border text-muted-foreground hover:text-foreground';
</script>

<div
  role="group"
  aria-label={m.budget_history_year_label()}
  class="flex min-w-0 items-center gap-2"
>
  <!-- Only the buttons scroll on a narrow screen: the older years stay in sight -->
  <div class="flex min-w-0 gap-2 overflow-x-auto p-0.5">
    {#each years.recent as year (year)}
      {const active = $derived(year === selected)}
      <button
        type="button"
        aria-pressed={active}
        onclick={() => onSelect(year)}
        class={['flex items-center', yearClass, yearStateClass(active)]}
      >
        {year}
      </button>
    {/each}
  </div>
  {#if years.older.length > 0}
    <Select.Root
      type="single"
      bind:value={() => olderYear?.toString() ?? '', (year) => year && onSelect(Number(year))}
    >
      <Select.Trigger
        aria-label={m.budget_older_years()}
        class={[
          yearClass,
          'data-[size=default]:h-11 md:data-[size=default]:h-9',
          yearStateClass(olderYear !== null),
          // The select has a background of its own in the dark theme
          olderYear === null
            ? 'dark:bg-transparent dark:hover:bg-transparent'
            : 'dark:bg-primary/15 dark:hover:bg-primary/15'
        ]}
      >
        {olderYear ?? m.budget_older_years()}
      </Select.Trigger>
      <Select.Content class="max-h-72">
        {#each years.older as year (year)}
          <Select.Item value={String(year)} label={String(year)} class="tabular-nums" />
        {/each}
      </Select.Content>
    </Select.Root>
  {/if}
</div>
