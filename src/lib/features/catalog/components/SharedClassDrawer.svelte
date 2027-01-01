<script lang="ts">
  import TrainFront from '@lucide/svelte/icons/train-front';
  import type { PrototypeView } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { PrototypePicker } from '#lib/features/prototypes/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { RollingStockEditor } from '../RollingStockEditor.svelte';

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
  let missing = $state<string>();

  // Vehicles of the same class can still have different prototypes
  const currentId = $derived.by(() => {
    const [first, ...others] = unitIds.map((id) => editor.formState.get(id)?.prototypeId);
    return others.every((id) => id === first) ? (first ?? null) : null;
  });

  async function save() {
    const prototype = selected;
    if (isSaving) return;
    if (!prototype && currentId) {
      // The class is still the one they have
      onClose();
      return;
    }
    if (!prototype) {
      missing = m.prototypes_validation_required();
      return;
    }
    isSaving = true;
    error = null;
    const result = await editor.savePrototypeChanges(unitIds, (form) => {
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
    isSaving = false;
    if (result.ok) onClose();
    else error = m.edit_save_error();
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

  <DrawerForm onSubmit={save}>
    <PrototypePicker
      id="shared-class-prototype"
      selectedId={selected?.id ?? currentId}
      onSelect={(prototype) => {
        selected = prototype;
        missing = undefined;
      }}
      error={missing}
      disabled={isSaving}
    />
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.specs_drawer_cancel()}
      submitLabel={m.specs_drawer_save()}
      onCancel={requestClose}
      submitting={isSaving}
    />
  {/snippet}
</DrawerShell>
