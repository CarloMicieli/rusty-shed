<script lang="ts">
  import * as Tooltip from '$lib/components/ui/tooltip';
  import AddCollectionItemDrawer from '$lib/features/collection/components/AddCollectionItemDrawer.svelte';

  let { onSuccess }: { onSuccess: () => void } = $props();
</script>

<Tooltip.Provider>
  <AddCollectionItemDrawer open onClose={() => {}} {onSuccess} />
</Tooltip.Provider>
