<script lang="ts">
  import {
    DrawerFooter,
    DrawerForm,
    DrawerShell,
    FormInput
  } from '#lib/components/drawer/index.ts';

  interface Props {
    onSave: () => Promise<boolean>;
    onRetry?: () => void;
    isLoading?: boolean;
    hasFailed?: boolean;
  }

  let { onSave, onRetry, isLoading, hasFailed }: Props = $props();

  let name = $state('');
  let shared = $state('');
  let isTouched = $state(false);

  async function submit() {
    isTouched = true;
    if (shared && name) await onSave();
  }
</script>

<DrawerShell open onClose={() => {}} labelledby="title">
  {#snippet header()}<h2 id="title">Form</h2>{/snippet}
  {#snippet stickyBand()}
    <FormInput label="Shared" bind:value={shared} error={isTouched && !shared ? 'Needed' : ''} />
  {/snippet}
  <DrawerForm onSubmit={submit} {isLoading} {hasFailed} {onRetry}>
    <FormInput label="Name" bind:value={name} error={isTouched && !name ? 'Needed' : ''} />
  </DrawerForm>
  {#snippet footer()}
    <DrawerFooter cancelLabel="Cancel" submitLabel="Save" onCancel={() => {}} />
  {/snippet}
</DrawerShell>
