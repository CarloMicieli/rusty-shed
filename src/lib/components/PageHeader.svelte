<script lang="ts">
  /**
   * PageHeader Component
   * Standardized 3-tier page header following "My Collection" template
   *
   * Tier 1: Subtitle/Section (uppercase, tracking-widest)
   * Tier 2: Title (h1, bold)
   * Tier 3: Description (text-sm, muted)
   *
   * In small windows it takes no space: the PageBar at the top shows the title and the actions.
   */
  import type { Snippet } from 'svelte';
  import { pageBar } from '#lib/state/page-bar.svelte.ts';

  interface Props {
    title: string;
    subtitle: string;
    description: string;
    class?: string;
    /** `HeaderAction`s and menus, which fit in the PageBar too */
    actions?: Snippet;
  }

  const { title, subtitle, description, class: className = '', actions }: Props = $props();

  $effect(() => pageBar.show({ title, actions }));
</script>

{#if pageBar.isWide}
  <div class={['flex items-center justify-between gap-4', className]}>
    <div class="flex flex-col gap-1">
      <p class="text-sm font-semibold tracking-[0.2em] text-muted-foreground uppercase">
        {subtitle}
      </p>
      <h1 class="text-3xl font-bold">{title}</h1>
      <p class="text-sm text-muted-foreground">{description}</p>
    </div>
    {#if actions}
      <div class="flex items-center gap-3">
        {@render actions()}
      </div>
    {/if}
  </div>
{/if}
