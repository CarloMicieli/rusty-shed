<script lang="ts">
  import { untrack } from 'svelte';
  import type { TrackInventoryItemView } from '#lib/bindings.ts';
  import { Button, Input } from '#lib/components/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { MAX_COUNT } from '#lib/schemas/common.ts';
  import type { SafeResult } from '#lib/shared/domain/index.ts';
  import { trackTitle } from '../utils/track-items';

  interface Props {
    item: TrackInventoryItemView;
    onSave: (quantity: number, required: number) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { item, onSave, onClose }: Props = $props();

  let quantity = $state(untrack(() => String(item.quantity)));
  let required = $state(untrack(() => String(item.required)));
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (isSaving) return;
    const have = Number(quantity);
    const need = Number(required);
    // With none left the piece would leave the inventory, which has its own action
    if (!Number.isInteger(have) || have < 1 || !Number.isInteger(need) || need < 0) {
      error = m.track_validation_quantities();
      return;
    }
    if (have > MAX_COUNT || need > MAX_COUNT) {
      error = m.spare_parts_validation_count();
      return;
    }
    isSaving = true;
    error = null;
    const result = await onSave(have, need);
    isSaving = false;
    if (result.ok) {
      onClose();
    } else {
      console.error('[Tracks] Failed to save the quantities:', result.error);
      error = m.track_error_save_quantities();
    }
  }
</script>

<Dialog.Root open onOpenChange={(open) => !open && onClose()}>
  <Dialog.Content class="sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{m.track_edit_quantities()}</Dialog.Title>
      <Dialog.Description>{trackTitle(item.track_product)}</Dialog.Description>
    </Dialog.Header>
    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <div class="grid grid-cols-2 gap-4">
        <label class="space-y-1 text-sm text-muted-foreground">
          {m.track_have()}
          <Input type="number" min="1" class="h-11 text-foreground" bind:value={quantity} />
        </label>
        <label class="space-y-1 text-sm text-muted-foreground">
          {m.track_need()}
          <Input type="number" min="0" class="h-11 text-foreground" bind:value={required} />
        </label>
      </div>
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
