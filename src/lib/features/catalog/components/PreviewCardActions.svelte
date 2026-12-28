<script lang="ts">
  /**
   * PreviewCardActions — delete trigger button + confirmation dialog for RailwayModelPreviewCard.
   *
   * Rendered only when the parent has an `onDelete` handler. Contains:
   *   - A ghost icon button (revealed when it has the focus, or on card hover via Tailwind
   *     `group-hover:` utilities applied by the parent's `group` class on the Card root).
   *   - An AlertDialog asking the user to confirm before the deletion is committed.
   */

  interface Props {
    /** Unique identifier of the model being deleted. */
    modelId: string;
    /** What the model is called in the confirmation dialog body. */
    modelSeries: string;
    /** The owned vehicles that leave the collection with it. */
    vehicleIds: string[];
    /** Invoked with `modelId` after the user confirms deletion. */
    onDelete: (modelId: string) => void;
  }

  let { modelId, modelSeries, vehicleIds, onDelete }: Props = $props();

  import { Button } from '#lib/components/ui/button/index.ts';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import DeleteModelDialog from './DeleteModelDialog.svelte';
  import * as m from '#lib/paraglide/messages.js';

  let showDeleteDialog = $state(false);
</script>

<!-- Delete trigger: hidden by default, revealed on focus and on card hover via parent's `group` class -->
<Button
  variant="ghost"
  size="icon"
  class="-mt-1 -mr-1 h-7 w-7 shrink-0 opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus-visible:opacity-100"
  aria-label={m.components_deleteButton()}
  onclick={(e) => {
    e.stopPropagation();
    showDeleteDialog = true;
  }}
>
  <Trash2 class="h-3.5 w-3.5 text-zinc-500 hover:text-red-400" />
</Button>

<!-- Delete confirmation dialog -->
<DeleteModelDialog
  bind:open={showDeleteDialog}
  name={modelSeries}
  {vehicleIds}
  onConfirm={() => onDelete(modelId)}
/>
