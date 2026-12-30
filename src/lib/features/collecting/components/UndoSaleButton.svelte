<script lang="ts">
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { getCollectionContext } from '../CollectionState.svelte';

  interface Props {
    itemId: string;
    onUndone?: () => Promise<void>;
  }

  const { itemId, onUndone }: Props = $props();

  const collectionState = getCollectionContext();

  let asking = $state(false);
  let isUndoing = $state(false);

  async function undo() {
    asking = false;
    isUndoing = true;
    const result = await collectionState.updateItem(itemId, { kind: 'sale', data: { sale: null } });
    if (result.ok) {
      toaster.success(m.collection_item_sale_undone(), { duration: 3000 });
      await onUndone?.();
    } else {
      toaster.error(getErrorMessage(result.error), { duration: 5000 });
    }
    isUndoing = false;
  }
</script>

<Button variant="ghost" class="w-full" disabled={isUndoing} onclick={() => (asking = true)}>
  <Undo2 aria-hidden="true" />
  {m.collection_item_sale_undo()}
</Button>

<AlertDialog.Root bind:open={asking}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.collection_item_sale_undo()}</AlertDialog.Title>
      <AlertDialog.Description>{m.collection_item_sale_undo_message()}</AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={() => void undo()}>
        {m.collection_item_sale_undo()}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
