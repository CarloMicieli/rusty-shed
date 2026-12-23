<script lang="ts">
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface Props {
    /** Everything spent, accessories and decoders included */
    spent: number;
    accessories: number;
    decoders: number;
    currency: string;
  }

  const { spent, accessories, decoders, currency }: Props = $props();

  const sources = $derived(
    [
      { amount: spent - accessories - decoders, label: m.budget_source_models },
      { amount: accessories, label: m.budget_source_accessories },
      { amount: decoders, label: m.budget_source_decoders }
    ]
      .filter(({ amount }) => amount > 0)
      .map(({ amount, label }) =>
        label({ amount: regionalManager.formatCurrencyWith(amount, currency) })
      )
      .join(' · ')
  );
</script>

<!-- When it all went on models, the amount spent already says it all -->
{#if accessories > 0 || decoders > 0}
  <p class="text-xs font-normal text-muted-foreground tabular-nums">{sources}</p>
{/if}
