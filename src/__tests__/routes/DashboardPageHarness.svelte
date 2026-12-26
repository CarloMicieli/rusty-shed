<script lang="ts">
  import { untrack } from 'svelte';
  import { GlobalDrawers, setGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import DashboardPage from '../../routes/dashboard/+page.svelte';

  interface Props {
    drawers?: GlobalDrawers;
  }

  const { drawers = new GlobalDrawers() }: Props = $props();

  setGlobalDrawers(untrack(() => drawers));
</script>

<DashboardPage />
