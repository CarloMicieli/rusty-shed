<script lang="ts">
  import { onMount } from 'svelte';
  import { AddProductDrawer } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getTrackInventoryContext } from '../TrackInventoryState.svelte';
  import { trackOption } from '../utils/track-items';
  import TrackProductDialog from './TrackProductDialog.svelte';
  import { TrackPurchaseOptions } from './TrackPurchaseOptions.svelte';

  interface Props {
    onClose: () => void;
  }

  const { onClose }: Props = $props();

  const tracks = getTrackInventoryContext();
  const options = new TrackPurchaseOptions();
  let drawer = $state<AddProductDrawer>();
  let productOpen = $state(false);

  onMount(() => void options.load());

  async function handleProductCreated(id: string) {
    productOpen = false;
    const result = await options.reloadProducts();
    if (result.ok) drawer?.choose(id);
    else drawer?.fail(m.scenery_error_load_form());
  }
</script>

<AddProductDrawer
  bind:this={drawer}
  products={options.products.map(trackOption)}
  isLoading={options.isLoading}
  hasFailed={options.hasFailed}
  onRetry={() => void options.load()}
  {onClose}
  onCreateProduct={() => (productOpen = true)}
  onSave={(id, quantity) => tracks.addTrack(id, quantity)}
/>
<TrackProductDialog
  bind:open={productOpen}
  manufacturers={options.manufacturers}
  onSaved={(id) => void handleProductCreated(id)}
/>
