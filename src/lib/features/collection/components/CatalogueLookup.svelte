<script lang="ts">
  import { onDestroy } from 'svelte';
  import LoaderCircle from '@lucide/svelte/icons/loader-circle';
  import Search from '@lucide/svelte/icons/search';
  import { commands, type CatalogueModelView_Serialize } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { lookupErrorMessage } from '#lib/features/collection/utils/catalogueMapper.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    manufacturerId: string | null;
    productCode: string;
    /** Applies the model to the form; false when the user keeps their own details */
    onFound: (model: CatalogueModelView_Serialize) => boolean;
  }

  let { manufacturerId, productCode, onFound }: Props = $props();

  type Outcome = { status: 'loading' | 'success' } | { status: 'error'; message: string };

  // The outcome belongs to the model it was asked for: it no longer shows, or
  // applies, once the manufacturer or the product code are changed
  let lookup = $state.raw<{ key: string; outcome: Outcome } | null>(null);
  let destroyed = false;

  const key = $derived(`${manufacturerId ?? ''}/${productCode.trim()}`);
  const canLookUp = $derived(!!manufacturerId && !!productCode.trim());
  const outcome = $derived(lookup?.key === key ? lookup.outcome : null);
  const isLoading = $derived(outcome?.status === 'loading');

  onDestroy(() => {
    destroyed = true;
  });

  async function lookUp() {
    if (!manufacturerId || !canLookUp || isLoading) return;

    const request = { key, outcome: { status: 'loading' } as const };
    lookup = request;
    const isStale = () => destroyed || lookup !== request || key !== request.key;

    try {
      const model = await commands.lookupCatalogueModel({
        manufacturerId,
        productCode: productCode.trim()
      });
      if (isStale()) return;
      lookup = onFound(model) ? { key: request.key, outcome: { status: 'success' } } : null;
    } catch (error) {
      if (isStale()) return;
      lookup = {
        key: request.key,
        outcome: { status: 'error', message: lookupErrorMessage(error) }
      };
    }
  }
</script>

<div class="flex flex-wrap items-center gap-3">
  <Button
    type="button"
    variant="outline"
    size="sm"
    disabled={!canLookUp || isLoading}
    onclick={lookUp}
  >
    {#if isLoading}
      <LoaderCircle size={16} class="animate-spin" />
    {:else}
      <Search size={16} />
    {/if}
    {m.catalogue_lookup_button()}
  </Button>

  <p
    class={[
      'min-w-0 flex-1 text-xs',
      outcome?.status === 'error' ? 'text-destructive' : 'text-muted-foreground'
    ]}
    aria-live="polite"
  >
    {#if outcome?.status === 'loading'}
      {m.catalogue_lookup_loading()}
    {:else if outcome?.status === 'success'}
      {m.catalogue_lookup_success()}
    {:else if outcome?.status === 'error'}
      {outcome.message}
    {:else if !canLookUp}
      {m.catalogue_lookup_hint()}
    {/if}
  </p>
</div>
