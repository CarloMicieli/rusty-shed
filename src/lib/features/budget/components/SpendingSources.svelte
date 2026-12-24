<script lang="ts">
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface Props {
    /** Everything spent, accessories, decoders and spare parts included */
    spent: number;
    accessories: number;
    decoders: number;
    spareParts: number;
    currency: string;
  }

  const { spent, accessories, decoders, spareParts, currency }: Props = $props();

  const models = $derived(spent - accessories - decoders - spareParts);
  const sources = $derived(
    (
      [
        [models, m.budget_source_models],
        [accessories, m.budget_source_accessories],
        [decoders, m.budget_source_decoders],
        [spareParts, m.budget_source_spare_parts]
      ] as const
    )
      .filter(([amount]) => amount > 0)
      .map(([amount, label]) =>
        label({ amount: regionalManager.formatCurrencyWith(amount, currency) })
      )
  );
</script>

<!-- With models alone the amount spent already says it all -->
{#if accessories > 0 || decoders > 0 || spareParts > 0}
  <p class="text-xs font-normal text-muted-foreground tabular-nums">{sources.join(' · ')}</p>
{/if}
