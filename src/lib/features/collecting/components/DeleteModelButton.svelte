<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { CollectionItemView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { DeleteModelDialog } from '#lib/features/catalog/index.ts';
  import { cn } from '#lib/utils.ts';

  interface Props {
    item: CollectionItemView;
    /** Called once the user has confirmed */
    onDelete: (item: CollectionItemView) => void;
    disabled?: boolean;
    class?: string;
  }

  const { item, onDelete, disabled = false, class: className }: Props = $props();

  const model = $derived(item.railwayModel);
  let asking = $state(false);
</script>

<Button
  variant="ghost"
  {disabled}
  class={cn('text-destructive hover:text-destructive', className)}
  onclick={() => (asking = true)}
>
  <Trash2 aria-hidden="true" />
  {m.components_deleteButton()}
</Button>

<DeleteModelDialog
  bind:open={asking}
  name={model.description || `${model.manufacturer} ${model.productCode}`}
  vehicleIds={item.rollingStocks.map(({ id }) => id)}
  onConfirm={() => onDelete(item)}
/>
