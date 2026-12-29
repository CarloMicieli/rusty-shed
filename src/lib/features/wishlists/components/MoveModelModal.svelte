<script lang="ts">
  import type { WishlistPreview } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';

  interface Props {
    open: boolean;
    otherTargets: WishlistPreview[];
    onClose: () => void;
    onMove: (toWishlistId: string) => void;
  }

  const { open, otherTargets, onClose, onMove }: Props = $props();
</script>

<Dialog.Root {open} onOpenChange={(value) => !value && onClose()}>
  <Dialog.Content>
    <Dialog.Header>
      <Dialog.Title>{m.wishlists_move_model_title()}</Dialog.Title>
      <Dialog.Description>{m.wishlists_move_destination_label()}</Dialog.Description>
    </Dialog.Header>
    <ul class="max-h-80 space-y-2 overflow-y-auto p-0.5">
      {#each otherTargets as target (target.id)}
        <li>
          <button
            type="button"
            onclick={() => onMove(target.id)}
            class="flex min-h-11 w-full cursor-pointer items-center gap-3 rounded-md border border-border px-3 text-left text-sm outline-none hover:border-primary focus-visible:ring-2 focus-visible:ring-ring"
          >
            <span class="min-w-0 flex-1 truncate">{target.name}</span>
            <span class="text-muted-foreground tabular-nums">{target.openCount}</span>
          </button>
        </li>
      {/each}
    </ul>
  </Dialog.Content>
</Dialog.Root>
