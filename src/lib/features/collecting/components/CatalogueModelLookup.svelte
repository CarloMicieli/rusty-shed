<script lang="ts">
  /** The lookup of the forms that save the vehicles of the catalogue without showing them */
  import type { CatalogueModelView_Serialize } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { catalogueExtrasFor, type CatalogueModel } from '#lib/utils/catalogue-extras.ts';
  import { toCatalogueModel } from '../utils/catalogueMapper';
  import CatalogueLookup from './CatalogueLookup.svelte';

  interface Props {
    manufacturerId: string | null;
    productCode: string;
    /** What was found before, which no longer counts once the model is another */
    catalogue: CatalogueModel | null;
    /** Asks before replacing what was entered */
    hasDetails: boolean;
    disabled?: boolean;
    /** Says that a model entered by hand has no vehicles */
    warnsWithoutVehicles?: boolean;
    onFound: (model: CatalogueModelView_Serialize, catalogue: CatalogueModel) => void;
  }

  const {
    manufacturerId,
    productCode,
    catalogue,
    hasDetails,
    disabled = false,
    warnsWithoutVehicles = false,
    onFound
  }: Props = $props();

  const found = $derived(catalogueExtrasFor({ manufacturerId, productCode, catalogue }));

  function handleFound(model: CatalogueModelView_Serialize): boolean {
    if (hasDetails && !window.confirm(m.catalogue_lookup_replace_confirm())) return false;
    onFound(model, toCatalogueModel(model));
    return true;
  }
</script>

<div class="space-y-2">
  <CatalogueLookup {manufacturerId} {productCode} {disabled} onFound={handleFound} />
  <div class="space-y-1 text-xs text-muted-foreground">
    {#if found && found.rollingStocks.length > 0}
      <p>{m.catalogue_lookup_vehicles({ count: found.rollingStocks.length })}</p>
    {/if}
    {#if found && found.incompleteCount > 0}
      <p>{m.catalogue_lookup_incomplete_vehicles({ count: found.incompleteCount })}</p>
    {:else if !found && warnsWithoutVehicles}
      <p>{m.catalogue_lookup_no_vehicles()}</p>
    {/if}
  </div>
</div>
