<script lang="ts">
  import TrainFront from '@lucide/svelte/icons/train-front';
  import type { PrototypeView } from '#lib/bindings.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import { PrototypePicker } from '#lib/features/prototypes/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { RollingStockEditor } from '../useRollingStockEditor.svelte';

  interface Props {
    /** The vehicles that all get the prototype */
    unitIds: string[];
    editor: RollingStockEditor;
    onClose: () => void;
  }

  const { unitIds, editor, onClose }: Props = $props();

  let selected = $state.raw<PrototypeView | null>(null);
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  // Vehicles of the same class can still have different prototypes
  const currentId = $derived.by(() => {
    const [first, ...others] = unitIds.map((id) => editor.formState.get(id)?.prototypeId);
    return others.every((id) => id === first) ? (first ?? null) : null;
  });

  async function save() {
    const prototype = selected;
    if (!prototype || isSaving) return;
    isSaving = true;
    error = null;
    try {
      await editor.savePrototypeChanges(unitIds, (form) => {
        const isSameKind = form.category === prototype.category;
        return {
          prototypeId: prototype.id,
          // Liveries belong to a company
          liveryId: form.railwayCompanyId === prototype.railwayCompanyId ? form.liveryId : null,
          // What each vehicle is within the set doesn't change with the class
          rollingStockType: isSameKind ? form.subcategory : null,
          serviceLevel: isSameKind ? form.serviceLevel : null
        };
      });
      onClose();
    } catch (err) {
      console.error('Failed to change the class of the units:', err);
      error = m.edit_save_error();
    } finally {
      isSaving = false;
    }
  }
</script>

<DrawerShell
  open
  {onClose}
  size="md"
  hasChanges={selected !== null && selected.id !== currentId}
  labelledby="shared-class-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="shared-class-title"
      title={m.prototypes_class()}
      subtitle={m.spec_applies_to_all({ count: unitIds.length })}
      icon={TrainFront}
      onClose={requestClose}
    />
  {/snippet}

  <PrototypePicker
    id="shared-class-prototype"
    selectedId={selected?.id ?? currentId}
    onSelect={(prototype) => (selected = prototype)}
    disabled={isSaving}
  />

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.specs_drawer_cancel()}
      submitLabel={m.specs_drawer_save()}
      onCancel={requestClose}
      onSubmit={save}
      submitting={isSaving}
      disabled={!selected}
    />
  {/snippet}
</DrawerShell>
