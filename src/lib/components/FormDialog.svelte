<script lang="ts">
  /** A dialog with a form in it, which asks before what was typed is lost */
  import { tick, type Snippet } from 'svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import { guardNavigation } from '#lib/navigation-guard.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    open?: boolean;
    hasChanges: boolean;
    /** Keeps the dialog open while it saves */
    isBusy?: boolean;
    onClose: () => void;
    class?: string;
    children: Snippet<[{ requestClose: () => void }]>;
  }

  const {
    open = true,
    hasChanges,
    isBusy = false,
    onClose,
    class: className,
    children
  }: Props = $props();

  let isAsking = $state(false);
  /** Goes on to the page that was requested while the form had changes */
  let leavePage: (() => void) | null = null;

  /** Some fields, such as prices, take what was typed only when they lose the focus */
  function commitFocusedField() {
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  }

  function requestClose() {
    if (isBusy) return;
    commitFocusedField();
    if (hasChanges) isAsking = true;
    else onClose();
  }

  function keepEditing() {
    leavePage = null;
    isAsking = false;
  }

  function discard() {
    const leave = leavePage;
    keepEditing();
    onClose();
    // Once the dialog is closed, nothing holds the navigation any more
    if (leave) void tick().then(leave);
  }

  $effect(() => {
    if (!open) return;
    return guardNavigation({
      hasChanges: () => {
        commitFocusedField();
        return hasChanges;
      },
      ask: (leave) => {
        leavePage = leave;
        isAsking = true;
      }
    });
  });
</script>

<Dialog.Root bind:open={() => open, (next) => !next && requestClose()}>
  <Dialog.Content class={className}>
    {@render children({ requestClose })}
  </Dialog.Content>
</Dialog.Root>

{#if open && isAsking}
  <AlertDialog.Root open onOpenChange={(next) => !next && keepEditing()}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.drawer_discard_title()}</AlertDialog.Title>
        <AlertDialog.Description>{m.drawer_discard_description()}</AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <Button type="button" variant="ghost" onclick={discard}>
          {m.drawer_discard_confirm()}
        </Button>
        <AlertDialog.Cancel class={buttonVariants()}>
          {m.drawer_discard_cancel()}
        </AlertDialog.Cancel>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
