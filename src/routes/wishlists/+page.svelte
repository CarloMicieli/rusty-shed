<script lang="ts">
  import { collectionState } from '#lib/features/collection/index.ts';
  import WishlistsDashboard from '#lib/features/wishlists/WishlistsDashboard.svelte';
</script>

<WishlistsDashboard onPurchased={() => void collectionState.forceRefresh()} />
