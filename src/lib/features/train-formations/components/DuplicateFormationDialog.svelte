<script lang="ts">
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    name: string;
    onChoose: (withModels: boolean) => void;
    onClose: () => void;
  }

  const { name, onChoose, onClose }: Props = $props();
</script>

<AlertDialog.Root open onOpenChange={(open) => !open && onClose()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.formations_duplicate_formation()}</AlertDialog.Title>
      <AlertDialog.Description>
        {m.formations_duplicate_description({ name })}
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={() => onChoose(false)}>
        {m.formations_duplicate_without_models()}
      </AlertDialog.Action>
      <AlertDialog.Action onclick={() => onChoose(true)}>
        {m.formations_duplicate_with_models()}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
