<script lang="ts">
  import DrawerShell from '#lib/components/drawer/DrawerShell.svelte';

  interface Props {
    open: boolean;
    onClose: () => void;
    hasChanges?: boolean;
    size?: 'md' | 'lg' | 'xl';
    error?: string | null;
    discardTitle?: string;
    discardDescription?: string;
    discardConfirm?: string;
    discardCancel?: string;
    /** What the body shows besides its text and its button */
    content?: 'none' | 'field' | 'picker' | 'options';
  }

  let {
    open,
    onClose,
    hasChanges = false,
    size = 'lg',
    error = null,
    discardTitle,
    discardDescription,
    discardConfirm,
    discardCancel,
    content = 'none'
  }: Props = $props();
</script>

<DrawerShell
  {open}
  {onClose}
  {hasChanges}
  {size}
  {error}
  {discardTitle}
  {discardDescription}
  {discardConfirm}
  {discardCancel}
  labelledby="test-drawer-title"
>
  {#snippet header({ requestClose })}
    <div>
      <h2 id="test-drawer-title">Test Drawer</h2>
      <button type="button" onclick={() => requestClose()} aria-label="close drawer">
        Close
      </button>
    </div>
  {/snippet}

  <p>Drawer body content</p>
  <button type="button">Body action</button>
  {#if content === 'field'}
    <button type="submit" aria-hidden="true" tabindex="-1">Hidden</button>
    <input aria-label="Disabled field" disabled />
    <input aria-label="First field" />
    <input aria-label="Second field" />
  {:else if content === 'picker'}
    <label for="picker">Picker</label>
    <button type="button" id="picker">Choose</button>
  {:else if content === 'options'}
    <input type="radio" name="mode" aria-label="Yearly" />
    <input type="radio" name="mode" aria-label="Monthly" checked />
  {/if}

  {#snippet footer({ requestClose: _rc })}
    <div>Footer</div>
  {/snippet}
</DrawerShell>
