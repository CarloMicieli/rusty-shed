<script lang="ts">
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    name: string;
    onConfirm: () => void;
    onClose: () => void;
  }

  const { name, onConfirm, onClose }: Props = $props();
</script>

<AlertDialog.Root open onOpenChange={(open) => !open && onClose()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.formations_delete_formation()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.formations_delete_description({ name })}
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={onConfirm}>{m.common_delete()}</AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
