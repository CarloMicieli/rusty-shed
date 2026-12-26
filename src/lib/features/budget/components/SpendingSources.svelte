<script lang="ts">
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';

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
  <p class="text-xs font-normal text-muted-foreground tabular-nums">
    {#each sources as source, index (source)}
      <!-- A line breaks between two sources, and within one only when it does not fit -->
      {index > 0 ? ' ' : ''}<span class="inline-block">
        {source}{index < sources.length - 1 ? ' ·' : ''}
      </span>
    {/each}
  </p>
{/if}
