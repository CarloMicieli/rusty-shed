<script lang="ts">
  import type { Component } from 'svelte';

  interface Props {
    label: string;
    /** As it is shown, already formatted */
    value: string;
    note?: string;
    icon?: Component;
    /** The background and the text color of the icon */
    iconClass?: string;
    /** When there is nothing to count */
    isEmpty?: boolean;
  }

  const { label, value, note, icon: Icon, iconClass, isEmpty = false }: Props = $props();
</script>

<!-- A group of a description list: the list is up to the parent -->
<div class="flex min-w-0 flex-col gap-1 rounded-lg border border-border bg-card p-4">
  <dt class="flex items-center gap-2 text-sm font-medium text-muted-foreground">
    {#if Icon}
      <span
        class={['flex size-9 shrink-0 items-center justify-center rounded-md', iconClass]}
        aria-hidden="true"
      >
        <Icon class="size-5" />
      </span>
    {/if}
    <span class="min-w-0 wrap-anywhere">{label}</span>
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
