<script lang="ts">
  import { onDestroy } from 'svelte';
  import LoaderCircle from '@lucide/svelte/icons/loader-circle';
  import Search from '@lucide/svelte/icons/search';
  import type { CatalogueModelView_Serialize } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { lookupErrorMessage } from '#lib/features/collecting/utils/catalogueMapper.ts';
  import { lacksNetworkAccess } from '#lib/state/network.svelte.ts';
  import { CatalogueLookupState } from './CollectionFormStates.svelte';
  import NetworkAccessNotice from './NetworkAccessNotice.svelte';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    manufacturerId: string | null;
    productCode: string;
    disabled?: boolean;
    /** Applies the model to the form; false when the user keeps their own details */
    onFound: (model: CatalogueModelView_Serialize) => boolean;
  }

  let { manufacturerId, productCode, disabled = false, onFound }: Props = $props();

  const lookup = new CatalogueLookupState(() => ({ manufacturerId, productCode }));
  const outcome = $derived(lookup.outcome);
  const isOffline = $derived(lacksNetworkAccess());

  onDestroy(() => lookup.stop());
</script>

<div class="flex flex-wrap items-center gap-3">
  <Button
    type="button"
    variant="outline"
    size="sm"
    disabled={disabled || isOffline || !lookup.canLookUp || lookup.isLoading}
    onclick={() => void lookup.lookUp(onFound)}
  >
    {#if lookup.isLoading}
      <LoaderCircle size={16} class="animate-spin" />
    {:else}
      <Search size={16} />
    {/if}
    {m.catalogue_lookup_button()}
  </Button>

  {#if isOffline}
    <NetworkAccessNotice />
  {/if}

  <p
    class={[
      'min-w-0 flex-1 basis-full text-xs sm:basis-0',
      outcome?.status === 'error' ? 'text-destructive' : 'text-muted-foreground'
    ]}
    aria-live="polite"
  >
    {#if outcome?.status === 'loading'}
      {m.catalogue_lookup_loading()}
    {:else if outcome?.status === 'success'}
      {m.catalogue_lookup_success()}
    {:else if outcome?.status === 'error'}
      {lookupErrorMessage(outcome.error)}
    {:else if !lookup.canLookUp && !isOffline}
      {m.catalogue_lookup_hint()}
    {/if}
  </p>
</div>
