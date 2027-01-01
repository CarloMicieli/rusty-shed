<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import * as Popover from '#lib/components/ui/popover/index.ts';
  import { buttonVariants } from '#lib/components/ui/button/index.ts';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { cn } from '#lib/utils.js';
  import type { FilterGroup } from '#lib/utils/filter-groups.ts';
  import FilterOptionList from './FilterOptionList.svelte';

  interface Props {
    group: FilterGroup;
  }

  const { group }: Props = $props();

  let open = $state(false);

  const selected = $derived(group.options.filter((option) => option.selected));
</script>

<Popover.Root bind:open>
  <Popover.Trigger
    class={cn(
      buttonVariants({ variant: 'outline', size: 'default' }),
      selected.length > 0 && 'border-primary'
    )}
  >
    {group.title}
    {#if selected.length > 0}
      <Badge variant="default">{selected.length}</Badge>
    {/if}
    <ChevronDown aria-hidden="true" />
  </Popover.Trigger>
  <Popover.Content align="start" class="w-60 p-1">
    <FilterOptionList {group} />
  </Popover.Content>
</Popover.Root>
