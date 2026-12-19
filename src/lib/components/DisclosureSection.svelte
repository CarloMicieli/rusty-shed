<script lang="ts">
  import type { Snippet } from 'svelte';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';

  interface Props {
    title: string;
    /** What the closed section holds, so it only needs opening for the rest */
    summary?: string | null;
    open?: boolean;
    class?: string;
    children: Snippet;
  }

  let {
    title,
    summary,
    open = $bindable(false),
    class: className = '',
    children
  }: Props = $props();
</script>

<details bind:open class={['group/disclosure', className]}>
  <summary
    class="flex min-h-11 cursor-pointer list-none items-center gap-3 rounded-sm py-2 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring [&::-webkit-details-marker]:hidden"
  >
    <span class="shrink-0 font-medium text-foreground">{title}</span>
    <span class="min-w-0 flex-1 truncate text-right text-muted-foreground">
      {#if summary}
        <span class="group-open/disclosure:hidden">{summary}</span>
      {/if}
    </span>
    <ChevronDown
      aria-hidden="true"
      class="size-4 shrink-0 text-muted-foreground transition-transform group-open/disclosure:rotate-180 motion-reduce:transition-none"
    />
  </summary>
  <div class="pt-1 pb-3">
    {@render children()}
  </div>
</details>
