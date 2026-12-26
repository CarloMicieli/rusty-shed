<script lang="ts">
  import { collectionState } from '#lib/features/collecting/index.ts';
  import WishlistsDashboard from '#lib/features/wishlists/WishlistsDashboard.svelte';
</script>

<WishlistsDashboard onPurchased={() => void collectionState.forceRefresh()} />
