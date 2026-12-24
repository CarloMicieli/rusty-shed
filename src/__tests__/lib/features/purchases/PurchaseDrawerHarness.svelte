<script lang="ts">
  import * as Tooltip from '$lib/components/ui/tooltip';
  import { PublicationsState, setPublicationsContext } from '$lib/features/publications';
  import PurchaseDrawer from '$lib/features/purchases/PurchaseDrawer.svelte';
  import {
    SceneryInventoryService,
    setSceneryInventoryContext
  } from '$lib/features/scenery-inventory';
  import { SparePartsService, setSparePartsContext } from '$lib/features/spare-parts';
  import { TrackInventoryService, setTrackInventoryContext } from '$lib/features/track-inventory';

  const { onClose, onSaved }: { onClose: () => void; onSaved: () => void } = $props();

  setPublicationsContext(new PublicationsState());
  setTrackInventoryContext(new TrackInventoryService());
  setSceneryInventoryContext(new SceneryInventoryService());
  setSparePartsContext(new SparePartsService());
</script>

<Tooltip.Provider>
  <PurchaseDrawer {onClose} {onSaved} />
</Tooltip.Provider>
