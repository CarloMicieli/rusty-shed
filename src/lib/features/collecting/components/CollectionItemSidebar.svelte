<script lang="ts">
  import type { CollectionItemView, SellerView } from '#lib/bindings.ts';
  import CollectionItemDetails from './CollectionItemDetails.svelte';

  interface Props {
    item: CollectionItemView;
    seller: SellerView | null;
    onItemUpdated?: () => Promise<void>;
  }

  let { item, seller, onItemUpdated }: Props = $props();
</script>

<aside class="w-full shrink-0 lg:w-80">
  <CollectionItemDetails {item} {seller} {onItemUpdated} />
</aside>
