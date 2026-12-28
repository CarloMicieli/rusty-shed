<script lang="ts">
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { buttonVariants } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    model: string;
    /** The other formations that the model is in */
    formationNames: string[];
    onMove: () => void;
    onKeepBoth: () => void;
    onClose: () => void;
  }

  const { model, formationNames, onMove, onKeepBoth, onClose }: Props = $props();
</script>

<AlertDialog.Root open onOpenChange={(open) => !open && onClose()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.formations_in_use_title()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.formations_in_use_description({ model, names: formationNames.join(', ') })}
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action class={buttonVariants({ variant: 'outline' })} onclick={onKeepBoth}>
        {m.formations_keep_both()}
      </AlertDialog.Action>
      <AlertDialog.Action onclick={onMove}>{m.formations_move_here()}</AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
