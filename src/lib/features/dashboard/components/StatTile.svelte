<script lang="ts">
  import type { Component } from 'svelte';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';

  interface Props {
    label: string;
    /** As it is shown, already formatted */
    value: string;
    note?: string;
    /** The page that the tile opens */
    href: string;
    icon: Component;
    /** The background and the text color of the icon */
    iconClass: string;
    /** When there is nothing to count */
    isEmpty?: boolean;
  }

  const { label, value, note, href, icon: Icon, iconClass, isEmpty = false }: Props = $props();
</script>

<!-- A group of a description list: the list is up to the parent -->
<div
  class="relative flex min-w-0 flex-col gap-1 rounded-lg border border-border bg-card p-4 transition-colors focus-within:ring-2 focus-within:ring-ring hover:border-primary"
>
  <dt class="flex items-center gap-2 text-sm font-medium text-muted-foreground lg:max-xl:gap-1">
    <span
      class={[
        'flex size-9 shrink-0 items-center justify-center rounded-md lg:max-xl:size-8',
        iconClass
      ]}
      aria-hidden="true"
    >
      <Icon class="size-5" />
    </span>
    <!-- The link covers the whole tile -->
    <a
      {href}
      class="min-w-0 flex-1 wrap-anywhere hyphens-auto outline-none after:absolute after:inset-0"
    >
      {label}
    </a>
    <ChevronRight class="size-4 shrink-0 max-sm:hidden lg:max-xl:hidden" aria-hidden="true" />
  </dt>
  <dd
    class={[
      'text-2xl font-semibold wrap-anywhere tabular-nums',
      isEmpty ? 'text-muted-foreground' : 'text-foreground'
    ]}
  >
    {value}
  </dd>
  {#if note}
    <dd class="text-sm text-muted-foreground">{note}</dd>
  {/if}
</div>
