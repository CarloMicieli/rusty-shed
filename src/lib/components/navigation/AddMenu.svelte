<script lang="ts">
  import ShoppingBag from '@lucide/svelte/icons/shopping-bag';
  import Heart from '@lucide/svelte/icons/heart';
  import Wrench from '@lucide/svelte/icons/wrench';
  import * as m from '#lib/paraglide/messages.js';
  import BottomSheet from '#lib/components/BottomSheet.svelte';
  import type { AddMenuProps } from './types';

  let { open, onClose, onAddPurchase, onAddWishlistItem, onLogMaintenance }: AddMenuProps =
    $props();

  const actions = $derived([
    {
      id: 'purchase',
      icon: ShoppingBag,
      label: m.app_add_purchase(),
      hint: m.app_add_purchase_hint(),
      run: onAddPurchase
    },
    {
      id: 'wishlist',
      icon: Heart,
      label: m.app_add_wishlist(),
      hint: m.app_add_wishlist_hint(),
      run: onAddWishlistItem
    },
    {
      id: 'service',
      icon: Wrench,
      label: m.app_add_service(),
      hint: m.app_add_service_hint(),
      run: onLogMaintenance
    }
  ]);

  function choose(run: () => void) {
    onClose();
    run();
  }
</script>

<BottomSheet
  bind:open={
    () => open,
    (next) => {
      if (!next) onClose();
    }
  }
  title={m.app_add()}
  class="lg:hidden"
>
  <ul class="divide-y divide-border">
    {#each actions as action (action.id)}
      <li>
        <button
          type="button"
          class="flex min-h-16 w-full items-center gap-4 py-3 text-left"
          onclick={() => choose(action.run)}
        >
          <action.icon size={24} class="shrink-0 text-primary" />
          <span>
            <span class="block font-semibold">{action.label}</span>
            <span class="block text-sm text-muted-foreground">{action.hint}</span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
</BottomSheet>
