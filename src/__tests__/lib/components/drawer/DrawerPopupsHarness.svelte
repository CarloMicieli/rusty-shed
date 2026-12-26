<script lang="ts">
  import { DrawerShell, FormSelect, QuickAddShell } from '#lib/components/drawer/index.ts';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';

  interface Props {
    onClose: () => void;
    onDismiss?: () => void;
    quickAddOpen?: boolean;
  }

  let { onClose, onDismiss, quickAddOpen = false }: Props = $props();

  const options = [
    { value: 'e656', label: 'E.656' },
    { value: 'd445', label: 'D.445' }
  ];
</script>

<DrawerShell open {onClose} labelledby="popups-title">
  {#snippet header()}
    <h2 id="popups-title">Drawer</h2>
  {/snippet}
  <FormSelect label="Vehicle" {options} isSearchable />
  <FormSelect label="Category" {options} />
  <DatePickerInput id="date" placeholder="Date" />
  {#snippet footer()}{/snippet}
</DrawerShell>

<QuickAddShell open={quickAddOpen} title="Quick add" onDismiss={() => onDismiss?.()}>
  <input aria-label="Name" />
  {#snippet footer()}{/snippet}
</QuickAddShell>
