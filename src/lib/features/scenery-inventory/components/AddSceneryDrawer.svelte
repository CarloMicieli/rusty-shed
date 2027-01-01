<script lang="ts">
  import { onMount } from 'svelte';
  import { AddProductDrawer } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getSceneryInventoryContext } from '../SceneryInventoryState.svelte';
  import { sceneryOption } from '../utils/scenery-items';
  import { SceneryPurchaseOptions } from './SceneryFormStates.svelte';
  import SceneryProductDrawer from './SceneryProductDrawer.svelte';

  interface Props {
    onClose: () => void;
  }

  const { onClose }: Props = $props();

  const scenery = getSceneryInventoryContext();
  const options = new SceneryPurchaseOptions();
  let drawer = $state<AddProductDrawer>();
  let productOpen = $state(false);

  onMount(() => void options.load());

  async function handleProductCreated(id: string) {
    const result = await options.reloadProducts();
    if (result.ok) drawer?.choose(id);
    else drawer?.fail(m.scenery_error_load_form());
  }
</script>

<AddProductDrawer
  bind:this={drawer}
  products={options.products.map(sceneryOption)}
  isLoading={options.isLoading}
  hasFailed={options.hasFailed}
  onRetry={() => void options.load()}
  {onClose}
  onCreateProduct={() => (productOpen = true)}
  onSave={(id, quantity) => scenery.addProduct(id, quantity)}
/>
<SceneryProductDrawer bind:open={productOpen} onSaved={(id) => void handleProductCreated(id)} />
