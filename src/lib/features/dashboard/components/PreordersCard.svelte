<script lang="ts">
  import PackageIcon from '@lucide/svelte/icons/package';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';

  interface Props {
    count: number;
    /** When the next one is expected (YYYY-MM-DD), or null when no date is known */
    nextDate: string | null;
  }

  const { count, nextDate }: Props = $props();
</script>

<section
  aria-labelledby="home-preorders"
  class="flex items-center gap-3 rounded-lg border border-border bg-card p-4"
>
  <span
    class="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary/15 text-[color:var(--primary-text,var(--primary))]"
    aria-hidden="true"
  >
    <PackageIcon class="size-5" />
  </span>
  <div class="min-w-0">
    <h3 id="home-preorders" class="text-sm font-medium text-muted-foreground">
      {m.home_preorders()}
    </h3>
    <p
      class={[
        'text-2xl font-semibold tabular-nums',
        count === 0 ? 'text-muted-foreground' : 'text-foreground'
      ]}
    >
      {regionalManager.formatNumber(count)}
    </p>
    {#if nextDate}
      <p class="text-sm text-muted-foreground">
        {m.home_preorders_next({ date: regionalManager.formatDate(nextDate) })}
      </p>
    {/if}
  </div>
</section>
