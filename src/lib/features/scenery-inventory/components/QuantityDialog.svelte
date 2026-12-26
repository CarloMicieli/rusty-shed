<script lang="ts">
  import { untrack } from 'svelte';
  import type { SceneryInventoryItemView } from '#lib/bindings.ts';
  import { Button, Input } from '#lib/components/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { MAX_COUNT } from '#lib/schemas/common.ts';
  import { sceneryTitle } from '../utils/scenery-items';

  interface Props {
    item: SceneryInventoryItemView;
    /** Rejects when the quantity could not be saved */
    onSave: (quantity: number) => Promise<void>;
    onClose: () => void;
  }

  const { item, onSave, onClose }: Props = $props();

  let quantity = $state(untrack(() => String(item.quantity)));
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (isSaving) return;
    const units = Number(quantity);
    // With none left the product would leave the inventory, which has its own action
    if (!Number.isInteger(units) || units < 1) {
      error = m.scenery_validation_quantity();
      return;
    }
    if (units > MAX_COUNT) {
      error = m.spare_parts_validation_count();
      return;
    }
    isSaving = true;
    error = null;
    try {
      await onSave(units);
      onClose();
    } catch (err) {
      console.error('[Scenery] Failed to save the quantity:', err);
      error = m.scenery_error_save_quantity();
    } finally {
      isSaving = false;
    }
  }
</script>

<Dialog.Root open onOpenChange={(open) => !open && onClose()}>
  <Dialog.Content class="sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{m.scenery_quantity_edit()}</Dialog.Title>
      <Dialog.Description>{sceneryTitle(item.product)}</Dialog.Description>
    </Dialog.Header>
    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <label class="block space-y-1 text-sm text-muted-foreground">
        {m.scenery_stock()}
        <Input type="number" min="1" class="h-11 text-foreground" bind:value={quantity} />
      </label>
      {#if error}<p class="text-sm text-destructive" role="alert">{error}</p>{/if}
      <div class="flex justify-end gap-3">
        <Button type="button" variant="ghost" class="h-11 md:h-9" onclick={onClose}>
          {m.common_cancel()}
        </Button>
        <Button type="submit" class="h-11 md:h-9" disabled={isSaving}>{m.common_save()}</Button>
      </div>
    </form>
  </Dialog.Content>
</Dialog.Root>
