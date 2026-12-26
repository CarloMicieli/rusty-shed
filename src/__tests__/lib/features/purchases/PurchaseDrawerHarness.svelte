<script lang="ts">
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import { PublicationsState, setPublicationsContext } from '#lib/features/publications/index.ts';
  import PurchaseDrawer from '#lib/features/purchases/PurchaseDrawer.svelte';
  import {
    SceneryInventoryService,
    setSceneryInventoryContext
  } from '#lib/features/scenery-inventory/index.ts';
  import { SparePartsService, setSparePartsContext } from '#lib/features/spare-parts/index.ts';
  import {
    TrackInventoryService,
    setTrackInventoryContext
  } from '#lib/features/track-inventory/index.ts';

  const { onClose, onSaved }: { onClose: () => void; onSaved: () => void } = $props();

  setPublicationsContext(new PublicationsState());
  setTrackInventoryContext(new TrackInventoryService());
  setSceneryInventoryContext(new SceneryInventoryService());
  setSparePartsContext(new SparePartsService());
</script>

<Tooltip.Provider>
  <PurchaseDrawer {onClose} {onSaved} />
</Tooltip.Provider>
