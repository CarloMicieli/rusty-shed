<script lang="ts">
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import WishlistsDashboard from '#lib/features/wishlists/WishlistsDashboard.svelte';

  const collectionState = getCollectionContext();
</script>

<WishlistsDashboard onPurchased={() => void collectionState.forceRefresh()} />
