<script lang="ts">
  import { onMount } from 'svelte';
  import ClipboardList from '@lucide/svelte/icons/clipboard-list';
  import type {
    Evidence,
    FormationElementView,
    ServiceLevel,
    SetPlaceDetailsArgs
  } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { Textarea } from '#lib/components/index.ts';
  import { getPrototypeLibrary, LiveryPicker } from '#lib/features/prototypes/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { hasServiceLevel, prototypeName } from '#lib/utils/prototypes.ts';
  import { getServiceLevelOptions } from '#lib/utils/vehicle-options.ts';
  import { classLabel } from '../utils/vehicle-match';

  interface Props {
    /** The place in the train */
    element: FormationElementView;
    /** The drawer stays open, with the reason, when it wasn't saved */
    onSave: (args: SetPlaceDetailsArgs) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { element, onSave, onClose }: Props = $props();

  // The limits of the backend
  const MAX_ROAD_NUMBER_LENGTH = 50;
  const MAX_NOTE_LENGTH = 500;

  const prototypeLibrary = getPrototypeLibrary();

  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  const form = createDrawerForm({
    initial: () => ({
      serviceLevel: element.details.service_level ?? '',
      liveryId: element.details.livery_id ?? null,
      roadNumber: element.details.road_number ?? '',
      evidence: element.details.evidence ?? '',
      note: element.details.note ?? ''
    })
  });

  const prototypeClass = $derived(classLabel({ service_level: element.prototype.serviceLevel }));
  const asPrototype = $derived(
    prototypeClass
      ? m.rolling_stock_as_prototype_value({ value: prototypeClass })
      : m.rolling_stock_as_prototype()
  );
  const classOptions = $derived([
    { value: '', label: asPrototype },
    ...getServiceLevelOptions()
      .filter(({ id }) => id !== '')
      .map(({ id, label }) => ({ value: id, label }))
  ]);
  const evidenceOptions = [
    { value: '', label: m.formations_evidence_none() },
    { value: 'DOCUMENTED', label: m.formations_evidence_documented() },
    { value: 'ASSUMED', label: m.formations_evidence_assumed() }
  ];

  onMount(() => {
    void prototypeLibrary.load();
  });

  async function handleSubmit() {
    if (isSubmitting) return;
    const { serviceLevel, liveryId, roadNumber, evidence, note } = form.values;
    isSubmitting = true;
    error = null;
    const result = await onSave({
      service_level: (serviceLevel || null) as ServiceLevel | null,
      livery_id: liveryId,
      road_number: roadNumber.trim() || null,
      evidence: (evidence || null) as Evidence | null,
      note: note.trim() || null
    });
    isSubmitting = false;
    if (result.ok) onClose();
    else error = getErrorMessage(result.error);
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={form.isDirty}
  labelledby="place-details-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="place-details-title"
      title={m.formations_place_details()}
      subtitle={`${prototypeName(element.prototype)} · ${element.prototype.railwayCompanyName}`}
      icon={ClipboardList}
      onClose={requestClose}
    />
  {/snippet}

  <form
    class="space-y-6"
    novalidate
    onsubmit={(event) => {
      event.preventDefault();
      void handleSubmit();
    }}
  >
    <!-- Lets Enter submit the form; the visible button is in the footer -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

    <p class="text-sm text-muted-foreground">{m.formations_place_details_hint()}</p>
    {#if hasServiceLevel(element.prototype.category)}
      <FormSelect
        id="place-class"
        label={m.rolling_stock_field_service_level()}
        options={classOptions}
        placeholder={asPrototype}
        bind:value={form.values.serviceLevel}
      />
    {/if}
    <LiveryPicker
      id="place-livery"
      companyId={element.prototype.railwayCompanyId}
      selectedId={form.values.liveryId}
      pendingLabel={element.details.livery ?? null}
      onSelect={(livery) => (form.values.liveryId = livery?.id ?? null)}
    />
    <FormInput
      id="place-road-number"
      label={m.rolling_stock_field_road_number()}
      maxLength={MAX_ROAD_NUMBER_LENGTH}
      bind:value={form.values.roadNumber}
    />
    <FormSelect
      id="place-evidence"
      label={m.formations_evidence()}
      options={evidenceOptions}
      placeholder={m.formations_evidence_none()}
      bind:value={form.values.evidence}
    />
    <div class="space-y-1">
      <label for="place-note" class="text-[10px] font-bold text-muted-foreground uppercase">
        {m.formations_place_note()}
      </label>
      <Textarea
        id="place-note"
        rows={3}
        maxlength={MAX_NOTE_LENGTH}
        bind:value={form.values.note}
      />
    </div>
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSubmitting}
    />
  {/snippet}
</DrawerShell>
