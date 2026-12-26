<script lang="ts">
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import { PublicationsState, setPublicationsContext } from '#lib/features/publications/index.ts';
  import PurchaseDrawer from '#lib/features/purchases/PurchaseDrawer.svelte';
  import { SparePartsService, setSparePartsContext } from '#lib/features/spare-parts/index.ts';

  const { onClose, onSaved }: { onClose: () => void; onSaved: () => void } = $props();

  setPublicationsContext(new PublicationsState());
  setSparePartsContext(new SparePartsService());
</script>

<Tooltip.Provider>
  <PurchaseDrawer {onClose} {onSaved} />
</Tooltip.Provider>
