<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import * as Popover from '$lib/components/ui/popover';
  import { buttonVariants } from '$lib/components/ui/button';
  import { Badge } from '$lib/components/ui/badge';
  import { cn } from '$lib/utils.js';
  import type { FilterGroup } from '../utils/filter-groups';

  interface Props {
    group: FilterGroup;
  }

  const { group }: Props = $props();
  const uid = $props.id();

  let open = $state(false);

  const selected = $derived(group.options.filter((option) => option.selected));
</script>

<Popover.Root bind:open>
  <Popover.Trigger
    class={cn(
      buttonVariants({ variant: 'outline', size: 'default' }),
      !group.single && selected.length > 0 && 'border-primary'
    )}
  >
    {#if group.single}
      <span class="text-muted-foreground">{group.title}</span>
      {selected[0]?.label}
    {:else}
      {group.title}
      {#if selected.length > 0}
        <Badge variant="default">{selected.length}</Badge>
      {/if}
    {/if}
    <ChevronDown aria-hidden="true" />
  </Popover.Trigger>
  <Popover.Content align="start" class="max-h-80 w-60 overflow-y-auto p-1">
    <fieldset>
      <legend class="sr-only">{group.title}</legend>
      {#each group.options as option (option.value)}
        <label
          class="flex min-h-9 cursor-pointer items-center gap-3 rounded-sm px-2 text-sm hover:bg-accent has-focus-visible:ring-2 has-focus-visible:ring-ring"
        >
          <input
            type={group.single ? 'radio' : 'checkbox'}
            name="{uid}-{group.id}"
            class="size-4 shrink-0 accent-primary outline-none"
            checked={option.selected}
            onchange={option.onSelect}
          />
          <span class="min-w-0 flex-1 truncate">{option.label}</span>
          {#if option.count !== undefined}
            <span class="text-muted-foreground tabular-nums">{option.count}</span>
          {/if}
        </label>
      {/each}
    </fieldset>
  </Popover.Content>
</Popover.Root>
