<script lang="ts">
  import { setContext } from 'svelte';
  import DashboardPage from '../../routes/dashboard/+page.svelte';

  interface Props {
    openPurchaseDrawer?: () => void;
    openWishlistDrawer?: () => void;
    openLogMaintenanceDrawer?: (ownedRollingStockId?: string) => void;
  }

  let {
    openPurchaseDrawer = () => {},
    openWishlistDrawer = () => {},
    openLogMaintenanceDrawer = () => {}
  }: Props = $props();

  setContext('openPurchaseDrawer', () => openPurchaseDrawer());
  setContext('openWishlistDrawer', () => openWishlistDrawer());
  setContext('openLogMaintenanceDrawer', (id?: string) => openLogMaintenanceDrawer(id));
</script>

<DashboardPage />
