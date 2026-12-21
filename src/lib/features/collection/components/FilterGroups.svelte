<script lang="ts">
  import { buildFilterGroups, type FilterGroupsProps } from '../utils/filter-groups';
  import FilterChip from '$lib/components/FilterChip.svelte';

  interface Props extends FilterGroupsProps {
    /** Larger targets and text for touch screens */
    touch?: boolean;
  }

  const { touch = false, ...props }: Props = $props();

  const uid = $props.id();
  const groups = $derived(buildFilterGroups(props));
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
        <FilterChip {option} size={touch ? 'touch' : 'sm'} />
      {/each}
    </div>
  </section>
{/each}
