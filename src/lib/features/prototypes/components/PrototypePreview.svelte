<script lang="ts">
  import type { LiveryView } from '#lib/bindings.ts';
  import { FormSelect } from '#lib/components/drawer/index.ts';
  import { hasLiveryColours } from '#lib/components/rolling-stock-symbol/rolling-stock-symbol.ts';
  import RollingStockSymbol from '#lib/components/rolling-stock-symbol/RollingStockSymbol.svelte';
  import type { SymbolVehicle } from '#lib/components/rolling-stock-symbol/find-symbol.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    id: string;
    vehicle: SymbolVehicle;
    /** The liveries of the company; the ones that don't change the symbol are left out */
    liveries: LiveryView[];
  }

  const { id, vehicle, liveries }: Props = $props();

  /** The select shows no text for an option with an empty value */
  const USUAL = 'usual';

  let chosenId = $state(USUAL);

  const options = $derived(
    liveries
      .filter((livery) => hasLiveryColours(vehicle, livery.id))
      .map(({ id, name }) => ({ value: id, label: name }))
  );
  // The choice may not fit the vehicle any more, as the form can change it
  const liveryId = $derived(options.some(({ value }) => value === chosenId) ? chosenId : null);
</script>

<div class="space-y-4">
  <RollingStockSymbol {vehicle} {liveryId} class="w-full text-muted-foreground" />
  {#if options.length > 0}
    <FormSelect
      {id}
      label={m.prototypes_preview_livery()}
      options={[{ value: USUAL, label: m.prototypes_preview_usual_colours() }, ...options]}
      bind:value={() => liveryId ?? USUAL, (value) => (chosenId = value ?? USUAL)}
      hint={m.prototypes_preview_hint()}
    />
  {/if}
</div>
