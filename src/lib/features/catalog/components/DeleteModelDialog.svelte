<script lang="ts">
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    open: boolean;
    /** What the question calls the model */
    name: string;
    onConfirm: () => void;
  }

  let { open = $bindable(), name, onConfirm }: Props = $props();

  function handleConfirm() {
    open = false;
    onConfirm();
  }
</script>

<AlertDialog.Root bind:open>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.components_deleteConfirmTitle()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.components_deleteConfirmMessage({ model: name })}
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={handleConfirm}>{m.common_delete()}</AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
