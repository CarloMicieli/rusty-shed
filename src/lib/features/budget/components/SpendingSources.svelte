<script lang="ts">
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface Props {
    /** Everything spent, accessories, decoders, spare parts and publications included */
    spent: number;
    accessories: number;
    decoders: number;
    spareParts: number;
    publications: number;
    currency: string;
  }

  const { spent, accessories, decoders, spareParts, publications, currency }: Props = $props();

  const models = $derived(spent - accessories - decoders - spareParts - publications);
  const sources = $derived(
    (
      [
        [models, m.budget_source_models],
        [accessories, m.budget_source_accessories],
        [decoders, m.budget_source_decoders],
        [spareParts, m.budget_source_spare_parts],
        [publications, m.budget_source_publications]
      ] as const
    )
      .filter(([amount]) => amount > 0)
      .map(([amount, label]) =>
        label({ amount: regionalManager.formatCurrencyWith(amount, currency) })
      )
  );
</script>

<!-- With models alone the amount spent already says it all -->
{#if models !== spent}
  <p class="text-xs font-normal text-muted-foreground tabular-nums">{sources.join(' · ')}</p>
{/if}
