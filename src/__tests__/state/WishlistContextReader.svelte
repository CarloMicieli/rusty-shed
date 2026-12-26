<script lang="ts">
  import {
    getWishlistContext,
    setWishlistContext,
    type WishlistState
  } from '#lib/features/wishlists/WishlistState.svelte.ts';
  import { untrack } from 'svelte';

  interface Props {
    /** Set as the context first, when given */
    provided?: WishlistState;
    onRead: (state: WishlistState) => void;
  }

  const { provided, onRead }: Props = $props();

  untrack(() => {
    if (provided) setWishlistContext(provided);
    onRead(getWishlistContext());
  });
</script>
