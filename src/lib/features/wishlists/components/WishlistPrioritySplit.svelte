<script lang="ts">
  import type { WishlistItem } from '#lib/bindings.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { PRIORITY_LEVELS } from '../utils/priority';
  import { sumTargetPrices } from '../utils/wishlist-items';

  interface Props {
    /** The models still to buy, as in the total */
    items: WishlistItem[];
  }

  const { items }: Props = $props();

  const levels = $derived(
    PRIORITY_LEVELS.map((level) => ({
      ...level,
      totals: sumTargetPrices(items.filter(({ priority }) => priority === level.priority)).totals
    }))
  );
  // Amounts in different currencies can't share a bar
  const bars = $derived(
    sumTargetPrices(items)
      .totals.filter(({ amount }) => amount > 0)
      .map(({ currency }) => ({
        currency,
        parts: levels.map(({ priority, color, totals }) => ({
          priority,
          color,
          amount: totals.find((total) => total.currency === currency)?.amount ?? 0
        }))
      }))
  );

  const format = (totals: { amount: number; currency: string }[]) =>
    totals
      .map(({ amount, currency }) => regionalManager.formatCurrencyWith(amount, currency))
      .join(' + ') || '—';
</script>

{#if bars.length > 0}
  <div class="max-w-2xl space-y-2">
    <!-- The list below has the same amounts -->
    <div class="space-y-1.5" aria-hidden="true">
      {#each bars as { currency, parts } (currency)}
        <div class="flex items-center gap-2">
          {#if bars.length > 1}
            <span class="w-8 shrink-0 text-xs text-muted-foreground">{currency}</span>
          {/if}
          <div class="flex h-2.5 min-w-0 flex-1 gap-0.5 overflow-hidden rounded-full">
            {#each parts as { priority, color, amount } (priority)}
              {#if amount > 0}
                <div
                  data-priority={priority}
                  class={['min-w-1 basis-0', color]}
                  style:flex-grow={amount}
                ></div>
              {/if}
            {/each}
          </div>
        </div>
      {/each}
    </div>
    <ul class="grid grid-cols-3 gap-2 text-xs">
      {#each levels as { priority, color, label, totals } (priority)}
        <li class="min-w-0">
          <span class="flex items-center gap-1.5 text-muted-foreground">
            <span class={['size-2 shrink-0 rounded-full', color]} aria-hidden="true"></span>
            {label()}
          </span>
          <span class="font-medium text-foreground tabular-nums">{format(totals)}</span>
        </li>
      {/each}
    </ul>
  </div>
{/if}
