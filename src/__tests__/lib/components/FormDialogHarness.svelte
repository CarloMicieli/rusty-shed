<script lang="ts">
  import FormDialog from '#lib/components/FormDialog.svelte';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';

  interface Props {
    isBusy?: boolean;
    onClose: () => void;
  }

  const { isBusy = false, onClose }: Props = $props();

  let open = $state(true);
  let saved = $state('');
  /** As the price fields do, it takes the text when it loses the focus */
  const takeText = (event: FocusEvent & { currentTarget: HTMLInputElement }) =>
    (saved = event.currentTarget.value);

  function close() {
    open = false;
    onClose();
  }
</script>

<FormDialog {open} hasChanges={saved !== ''} {isBusy} onClose={close}>
  {#snippet children({ requestClose })}
    <Dialog.Title>A form</Dialog.Title>
    <input aria-label="Text" onblur={takeText} />
    <button type="button" onclick={requestClose}>Cancel</button>
  {/snippet}
</FormDialog>
