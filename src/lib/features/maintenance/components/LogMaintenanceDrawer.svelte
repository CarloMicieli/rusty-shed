<script lang="ts">
  import { resolve } from '$app/paths';
  import { untrack } from 'svelte';
  import { slide } from 'svelte/transition';
  import { getLocalTimeZone, parseDate, today } from '@internationalized/date';
  import X from '@lucide/svelte/icons/x';
  import Wrench from '@lucide/svelte/icons/wrench';
  import type { MaintenanceType } from '#lib/bindings.ts';
  import { toaster } from '#lib/toaster.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { maintenanceSchema } from '../schemas/maintenance-form';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerLoadError,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { Button, DatePickerInput } from '#lib/components/index.ts';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import {
    acceptedSparePart,
    spareProductTitle,
    sparePartsErrorMessage
  } from '#lib/features/spare-parts/index.ts';
  import { LogMaintenanceForm } from './MaintenanceFormStates.svelte';
  import { getMaintenanceTypes } from '#lib/utils/maintenance-types.ts';

  interface Props {
    open: boolean;
    /** Owned rolling stock to select when the drawer opens */
    initialLocoId?: string | null;
    onClose: () => void;
    onSuccess?: () => void;
  }

  let { open, initialLocoId = null, onClose, onSuccess }: Props = $props();

  function createInitialFormState() {
    return {
      selectedLocoId: initialLocoId,
      datePerformed: todayIsoDate(),
      maintenanceType: null as MaintenanceType | null,
      notes: '',
      initialCondition: '',
      nextMaintenanceDate: null as string | null,
      spareProductId: '',
      sparePieces: null as number | null
    };
  }

  let isSubmitting = $state(false);
  const serviceForm = new LogMaintenanceForm();
  let error = $state<string | null>(null);
  let formEl: HTMLFormElement | undefined = $state();

  const validators = zod(maintenanceSchema);
  const { form, errors, tainted, reset, isTainted, validateForm } = superForm(
    defaults(createInitialFormState(), validators),
    {
      SPA: true,
      dataType: 'json',
      validators
    }
  );

  const maintenanceTypes = getMaintenanceTypes();

  // Searchable combobox options derived from loaded rolling stocks
  const rsOptions = $derived(
    serviceForm.vehicles.map((rs) => ({
      value: rs.id,
      label: [rs.railwayCompanyName, rs.series, rs.roadNumber].filter(Boolean).join(' - ') || rs.id
    }))
  );

  // The vehicle of a card can be selected although its model is gone
  const hasNoVehicles = $derived(
    serviceForm.isLoaded && serviceForm.vehicles.length === 0 && !$form.selectedLocoId
  );

  // Cross-reference selected loco against existing maintenance cards
  const existingCardForLoco = $derived(
    serviceForm.cards.find((c) => c.ownedRollingStockId === $form.selectedLocoId) ?? null
  );

  // Smart-switch: does the selected loco already have a maintenance card?
  const hasMaintenanceCard = $derived(existingCardForLoco !== null);

  // Spare parts are optional: a service can be logged without tracking the stock
  const sparePart = $derived(acceptedSparePart($form.maintenanceType));
  const spareOptions = $derived(
    serviceForm.spareProducts
      .filter((product) => product.partType === sparePart)
      .map((product) => ({
        value: product.id,
        label: m.log_maintenance_spare_option({
          item: spareProductTitle(product),
          stock: product.stock
        })
      }))
  );

  const spareProduct = $derived(
    serviceForm.spareProducts.find(
      (product) => product.id === $form.spareProductId && product.partType === sparePart
    ) ?? null
  );

  const missingPieces = $derived(
    spareProduct ? Math.max(0, ($form.sparePieces ?? 0) - spareProduct.stock) : 0
  );

  const sparePiecesError = $derived(
    spareProduct && missingPieces > 0
      ? m.spare_parts_shortage({ available: spareProduct.stock, missing: missingPieces })
      : $errors.sparePieces?.[0]
  );

  const hasChanges = $derived(isTainted($tainted));

  // Reset form synchronously before render so isDirty is false when the
  // drawer first becomes visible — prevents a spurious Discard dialog on
  // re-open after a prior dirty session.
  $effect.pre(() => {
    if (open) {
      reset({ data: createInitialFormState() });
      error = null;
    }
  });

  // Load reference data after render (async is fine here).
  $effect(() => {
    if (open) {
      untrack(() => {
        void serviceForm.loadVehicles(initialLocoId);
        void serviceForm.loadSpareProducts();
      });
    }
  });

  // Clear error when loco selection changes
  $effect(() => {
    if ($form.selectedLocoId) error = null;
  });

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSubmitting || missingPieces > 0) return;
    isSubmitting = true;
    error = null;
    try {
      const { valid } = await validateForm({ update: true });
      const { selectedLocoId, sparePieces } = $form;
      if (!valid || !selectedLocoId) {
        void focusFirstError(formEl);
        return;
      }
      const trimmedCondition = !hasMaintenanceCard ? $form.initialCondition.trim() : '';
      let notesText = $form.notes.trim();
      if (trimmedCondition) {
        notesText = trimmedCondition + (notesText ? '\n' + notesText : '');
      }

      const nextMaintenanceDate = ($form.nextMaintenanceDate ?? '').trim() || null;

      const result = await serviceForm.save({
        ownedRollingStockId: selectedLocoId,
        datePerformed: $form.datePerformed,
        maintenanceType: $form.maintenanceType,
        notes: notesText || null,
        nextMaintenanceDate,
        // With a spare part, the form isn't valid without its pieces
        sparePart:
          spareProduct && sparePieces !== null
            ? { spareProductId: spareProduct.id, quantity: sparePieces }
            : null
      });
      if (!result.ok) {
        console.error('[LogMaintenanceDrawer] Submit error:', result.error);
        error = sparePartsErrorMessage(result.error, m.maintenance_add_event_error());
        return;
      }

      toaster.success({
        id: crypto.randomUUID(),
        title: m.maintenance_add_event_success(),
        duration: 3000
      });

      onSuccess?.();
      onClose();
    } finally {
      isSubmitting = false;
    }
  }
</script>

<DrawerShell
  {open}
  {onClose}
  size="xl"
  {hasChanges}
  labelledby="log-maintenance-drawer-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="log-maintenance-drawer-title"
      title={m.log_maintenance_drawer_title()}
      subtitle={m.log_maintenance_drawer_subtitle()}
      icon={Wrench}
      onClose={requestClose}
    />
  {/snippet}

  {#if hasNoVehicles}
    <div class="space-y-1 text-sm">
      <p class="font-medium text-foreground">{m.maintenance_create_card_no_vehicles()}</p>
      <p class="text-muted-foreground">{m.log_maintenance_no_vehicles_hint()}</p>
    </div>
  {:else if serviceForm.hasFailed}
    <DrawerLoadError onRetry={() => void serviceForm.loadVehicles(initialLocoId)} />
  {:else}
    <form bind:this={formEl} onsubmit={handleSubmit} class="space-y-5" novalidate>
      <!-- Hidden submit button to enable Enter-to-submit keyboard navigability -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

      <!-- Subject-First Selector: single searchable combobox -->
      <div class="space-y-2">
        <label
          for="loco-select"
          class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
        >
          {m.log_maintenance_select_loco_label()}
        </label>
        {#if serviceForm.isLoading}
          <div class="flex h-12 items-center px-4 text-sm text-muted-foreground">
            <span
              class="mr-2 h-4 w-4 animate-spin rounded-full border-2 border-border border-t-primary"
            ></span>
            {m.app_loading()}
          </div>
        {:else}
          <SearchableSelect
            id="loco-select"
            options={rsOptions}
            value={$form.selectedLocoId ?? ''}
            placeholder={m.log_maintenance_select_loco_placeholder()}
            aria-invalid={$errors.selectedLocoId ? 'true' : undefined}
            onSelect={(val) => {
              $form.selectedLocoId = val || null;
            }}
          />
        {/if}
        {#if $errors.selectedLocoId?.[0]}
          <p class="text-xs text-destructive">{$errors.selectedLocoId[0]}</p>
        {/if}
      </div>

      <!-- Dynamic form unfolding: appears after a loco is chosen -->
      {#if $form.selectedLocoId !== null}
        <!-- Status Lamp -->
        <div transition:slide={{ duration: 200 }} class="flex items-center gap-2">
          <span
            class="h-2.5 w-2.5 rounded-full {hasMaintenanceCard
              ? 'bg-green-500 shadow-[0_0_6px_2px_rgba(34,197,94,0.4)]'
              : 'bg-amber-500 shadow-[0_0_6px_2px_rgba(245,158,11,0.4)]'}"
          ></span>
          <span
            class="text-[11px] font-semibold tracking-widest uppercase {hasMaintenanceCard
              ? 'text-green-400'
              : 'text-amber-400'}"
          >
            {hasMaintenanceCard
              ? m.log_maintenance_status_active_card()
              : m.log_maintenance_status_new_card_required()}
          </span>
        </div>

        <!-- Initialize Maintenance Card section (only when no card exists) -->
        {#if !hasMaintenanceCard}
          <div
            transition:slide={{ duration: 250 }}
            class="space-y-4 rounded-sm border-t-2 border-primary/30 bg-background/40 px-4 pt-4 pb-4"
          >
            <h3 class="font-bebas text-xl tracking-widest text-foreground uppercase">
              {m.log_maintenance_init_card_section()}
            </h3>

            <!-- Initial Condition -->
            <div class="space-y-2">
              <label
                for="initial-condition"
                class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
              >
                {m.log_maintenance_initial_condition_label()}
              </label>
              <textarea
                id="initial-condition"
                class="flex min-h-[72px] w-full resize-none rounded-md border border-border bg-card px-3 py-2 text-sm text-foreground ring-offset-background transition-all focus:border-primary/50 focus:ring-2 focus:ring-ring focus:outline-none"
                placeholder={m.log_maintenance_initial_condition_placeholder()}
                value={$form.initialCondition as string}
                oninput={(e) => ($form.initialCondition = (e.target as HTMLTextAreaElement).value)}
              ></textarea>
            </div>
          </div>
        {/if}

        <!-- Add New Event section -->
        <div
          transition:slide={{ duration: 250 }}
          class="space-y-4 rounded-sm border-t-2 border-primary/30 bg-background/40 px-4 pt-4 pb-4"
        >
          <h3 class="font-bebas text-xl tracking-widest text-foreground uppercase">
            {m.log_maintenance_add_event_section()}
          </h3>

          <!-- Date Performed -->
          <div class="space-y-2">
            <label
              for="date-performed"
              class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
            >
              {m.maintenance_add_event_date_label()}
            </label>
            <DatePickerInput
              id="date-performed"
              class="h-10"
              bind:value={$form.datePerformed}
              maxValue={today(getLocalTimeZone())}
              aria-invalid={$errors.datePerformed ? 'true' : undefined}
              aria-describedby={$errors.datePerformed ? 'date-performed-error' : undefined}
            />
            {#if $errors.datePerformed?.[0]}
              <p id="date-performed-error" class="text-xs text-destructive">
                {$errors.datePerformed[0]}
              </p>
            {/if}
          </div>

          <div class="space-y-2">
            <label
              for="next-maintenance-date"
              class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
            >
              {m.maintenance_schedule_next_date_label()}
            </label>
            <div class="flex items-center gap-2">
              <DatePickerInput
                id="next-maintenance-date"
                class="h-10"
                bind:value={$form.nextMaintenanceDate}
                minValue={parseDate($form.datePerformed)}
                aria-invalid={$errors.nextMaintenanceDate ? 'true' : undefined}
                aria-describedby={$errors.nextMaintenanceDate
                  ? 'next-maintenance-date-error'
                  : undefined}
              />
              {#if $form.nextMaintenanceDate}
                <Button
                  type="button"
                  variant="ghost"
                  size="icon"
                  class="size-11 shrink-0 md:size-9"
                  aria-label={m.publications_acquired_clear()}
                  title={m.publications_acquired_clear()}
                  onclick={() => ($form.nextMaintenanceDate = null)}
                >
                  <X size={16} aria-hidden="true" />
                </Button>
              {/if}
            </div>
            {#if $errors.nextMaintenanceDate?.[0]}
              <p id="next-maintenance-date-error" class="text-xs text-destructive">
                {$errors.nextMaintenanceDate[0]}
              </p>
            {/if}
            <p class="text-xs leading-relaxed text-muted-foreground">
              {m.maintenance_schedule_next_date_hint()}
            </p>
          </div>

          <!-- Maintenance Type -->
          <div class="space-y-2">
            <label
              for="maintenance-type"
              class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
            >
              {m.maintenance_add_event_type_label()} *
            </label>
            <select
              id="maintenance-type"
              aria-required="true"
              aria-invalid={$errors.maintenanceType ? 'true' : undefined}
              aria-describedby={$errors.maintenanceType ? 'maintenance-type-error' : undefined}
              class="flex h-10 w-full rounded-md border border-border bg-card px-3 py-2 text-sm text-foreground ring-offset-background transition-all focus:border-primary/50 focus:ring-2 focus:ring-ring focus:outline-none disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive"
              value={$form.maintenanceType ?? ''}
              onchange={(e) => {
                const { value } = e.currentTarget;
                $form.maintenanceType =
                  maintenanceTypes.find((type) => type.value === value)?.value ?? null;
              }}
            >
              <option value="">{m.maintenance_add_event_type_placeholder()}</option>
              {#each maintenanceTypes as mt (mt.value)}
                <option value={mt.value}>{mt.label}</option>
              {/each}
            </select>
            {#if $errors.maintenanceType?.[0]}
              <p id="maintenance-type-error" class="text-xs text-destructive">
                {$errors.maintenanceType[0]}
              </p>
            {/if}
          </div>

          <!-- Spare parts, only for the services that use them -->
          {#if sparePart}
            {#if serviceForm.sparePartsFailed}
              <p class="text-xs text-destructive" role="alert">{m.spare_parts_error_load()}</p>
            {:else if spareOptions.length > 0}
              <FormSelect
                id="spare-product"
                label={m.log_maintenance_spare_product()}
                options={spareOptions}
                bind:value={$form.spareProductId as string}
                emptyOption={{ value: '', label: m.log_maintenance_spare_none() }}
                isSearchable
              />
              {#if spareProduct}
                <div>
                  <FormInput
                    id="spare-pieces"
                    type="number"
                    min="1"
                    label={m.log_maintenance_spare_pieces()}
                    bind:value={$form.sparePieces as number | null}
                    error={sparePiecesError}
                    required
                  />
                  {#if !sparePiecesError && $form.sparePieces}
                    <p class="mt-1 text-xs text-muted-foreground">
                      {m.log_maintenance_spare_left({
                        stock: spareProduct.stock - $form.sparePieces
                      })}
                    </p>
                  {/if}
                </div>
              {/if}
            {/if}
          {/if}

          <!-- Notes -->
          <div class="space-y-2">
            <label
              for="event-notes"
              class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
            >
              {m.maintenance_add_event_notes_label()}
            </label>
            <textarea
              id="event-notes"
              class="flex min-h-[80px] w-full resize-none rounded-md border border-border bg-card px-3 py-2 text-sm text-foreground ring-offset-background transition-all focus:border-primary/50 focus:ring-2 focus:ring-ring focus:outline-none"
              placeholder={m.maintenance_add_event_notes_placeholder()}
              value={$form.notes as string}
              oninput={(e) => ($form.notes = (e.target as HTMLTextAreaElement).value)}></textarea>
          </div>
        </div>
      {/if}
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    {#if hasNoVehicles}
      <DrawerFooter
        cancelLabel={m.maintenance_add_event_cancel()}
        submitLabel={m.maintenance_create_card_open_collection()}
        submitHref={resolve('collection')}
        onCancel={requestClose}
      />
    {:else}
      <DrawerFooter
        cancelLabel={m.maintenance_add_event_cancel()}
        submitLabel={m.log_maintenance_log_button()}
        onCancel={requestClose}
        onSubmit={() => void handleSubmit()}
        submitting={isSubmitting}
        disabled={serviceForm.hasFailed || missingPieces > 0}
      />
    {/if}
  {/snippet}
</DrawerShell>
