<script lang="ts">
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface Props {
    /** Everything spent, accessories included */
    spent: number;
    accessories: number;
    currency: string;
  }

  const { spent, accessories, currency }: Props = $props();

  const format = (amount: number) => regionalManager.formatCurrencyWith(amount, currency);
</script>

<!-- Without accessories the amount spent already says it all -->
{#if accessories > 0}
  <p class="text-xs font-normal text-muted-foreground tabular-nums">
    {m.budget_spent_sources({
      models: format(spent - accessories),
      accessories: format(accessories)
    })}
  </p>
{/if}
