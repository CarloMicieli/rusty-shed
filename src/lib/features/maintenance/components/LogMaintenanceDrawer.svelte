<script lang="ts">
  import { resolve } from '$app/paths';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { slide } from 'svelte/transition';
  import Wrench from '@lucide/svelte/icons/wrench';
  import {
    commands,
    type MaintenanceType,
    type MaintenanceCardView,
    type OwnedRollingStockView,
    type SpareProductView,
    type CollectionView
  } from '#lib/bindings.ts';
  import { safeInvoke } from '#lib/shared/services/TauriAdapter.ts';
  import { normalizeError } from '#lib/shared/services/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import { maintenanceSchema } from '#lib/schemas/maintenance-form.ts';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerLoadError,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import {
    acceptedSparePart,
    spareProductTitle,
    sparePartsErrorMessage
  } from '#lib/features/spare-parts/utils/spare-parts.ts';
  import { serviceableVehicles } from '../utils/maintenance-entries';
  import { getMaintenanceTypes } from '#lib/utils/maintenance-types.ts';

  interface Props {
    open: boolean;
    /** Owned rolling stock to select when the drawer opens */
    initialLocoId?: string | null;
    onClose: () => void;
    onSuccess?: () => void;
  }

  let { open, initialLocoId = null, onClose, onSuccess }: Props = $props();

  function getTodayLocal(): string {
    const now = new Date();
    const y = now.getFullYear();
    const mo = String(now.getMonth() + 1).padStart(2, '0');
    const d = String(now.getDate()).padStart(2, '0');
    return `${y}-${mo}-${d}`;
  }

  function createInitialFormState() {
    return {
      selectedLocoId: initialLocoId,
      datePerformed: getTodayLocal(),
      maintenanceType: null as string | null,
      notes: '',
      initialCondition: '',
      nextMaintenanceDate: null as string | null,
      spareProductId: '',
      sparePieces: null as number | null
    };
  }

  let isSubmitting = $state(false);
  let isLoadingRs = $state(false);
  let vehiclesLoaded = $state(false);
  /** Without the cards, a vehicle that has one would look as if it had none */
  let loadFailed = $state(false);
  let error = $state<string | null>(null);
  let rollingStocks = $state<OwnedRollingStockView[]>([]);
  let maintenanceCards = $state<MaintenanceCardView[]>([]);
  let spareProducts = $state.raw<SpareProductView[]>([]);
  let sparePartsFailed = $state(false);
  let formEl: HTMLFormElement | undefined = $state();

  const { form, errors, tainted, reset, isTainted, validateForm } = superForm(
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    createInitialFormState() as any,
    {
      SPA: true,
      dataType: 'json',
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      validators: zod(maintenanceSchema as any)
    }
  );

  const maintenanceTypes = getMaintenanceTypes();

  // Searchable combobox options derived from loaded rolling stocks
  const rsOptions = $derived(
    rollingStocks.map((rs) => ({
      value: rs.id,
      label: [rs.railwayCompanyName, rs.series, rs.roadNumber].filter(Boolean).join(' - ') || rs.id
    }))
  );

  // The vehicle of a card can be selected although its model is gone
  const hasNoVehicles = $derived(
    vehiclesLoaded && rollingStocks.length === 0 && !$form.selectedLocoId
  );

  // Cross-reference selected loco against existing maintenance cards
  const existingCardForLoco = $derived(
    maintenanceCards.find(
      (c) => c.ownedRollingStockId === ($form.selectedLocoId as string | null)
    ) ?? null
  );

  // Smart-switch: does the selected loco already have a maintenance card?
  const hasMaintenanceCard = $derived(existingCardForLoco !== null);

  // Spare parts are optional: a service can be logged without tracking the stock
  const sparePart = $derived(acceptedSparePart($form.maintenanceType as string | null));
  const spareOptions = $derived(
    spareProducts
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
    spareProducts.find(
      (product) => product.id === ($form.spareProductId as string) && product.partType === sparePart
    ) ?? null
  );

  const missingPieces = $derived(
    spareProduct ? Math.max(0, (($form.sparePieces as number | null) ?? 0) - spareProduct.stock) : 0
  );

  const sparePiecesError = $derived(
    spareProduct && missingPieces > 0
      ? m.spare_parts_shortage({ available: spareProduct.stock, missing: missingPieces })
      : ($errors.sparePieces?.[0] as string | undefined)
  );

  const hasChanges = $derived(isTainted($tainted));

  // Reset form synchronously before render so isDirty is false when the
  // drawer first becomes visible — prevents a spurious Discard dialog on
  // re-open after a prior dirty session.
  $effect.pre(() => {
    if (open) {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      reset({ data: createInitialFormState() as any });
      error = null;
    }
  });

  // Load reference data after render (async is fine here).
  $effect(() => {
    if (open) {
      void loadVehicles();
      void loadSpareProducts();
    }
  });

  // Clear error when loco selection changes
  $effect(() => {
    if ($form.selectedLocoId) error = null;
  });

  async function loadVehicles() {
    isLoadingRs = true;
    loadFailed = false;
    vehiclesLoaded = false;
    try {
      const [collection, cards] = await Promise.all([
        safeInvoke<CollectionView>('get_collection', { lang: getLocale() }),
        // Every card, not just the due ones: a vehicle can be serviced ahead of its date
        commands.getMaintenanceCards()
      ]);
      if (!collection.ok) {
        throw new Error(JSON.stringify(collection.error));
      }
      rollingStocks = serviceableVehicles(collection.data.items, initialLocoId);
      maintenanceCards = cards;
      vehiclesLoaded = true;
    } catch (err) {
      console.error('[LogMaintenanceDrawer] Failed to load the vehicles and their cards:', err);
      loadFailed = true;
    } finally {
      isLoadingRs = false;
    }
  }

  async function loadSpareProducts() {
    sparePartsFailed = false;
    try {
      spareProducts = await commands.getSpareProducts();
    } catch (err) {
      // The service can still be logged without them
      console.error('[LogMaintenanceDrawer] Failed to load spare parts:', err);
      sparePartsFailed = true;
    }
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSubmitting || missingPieces > 0) return;
    // The limits of the dates are on their inputs
    if (!formEl?.reportValidity()) return;
    isSubmitting = true;
    error = null;
    try {
      const { valid } = await validateForm({ update: true });
      if (!valid) {
        void focusFirstError(formEl);
        return;
      }
      const trimmedCondition = !hasMaintenanceCard ? ($form.initialCondition as string).trim() : '';
      let notesText = ($form.notes as string).trim();
      if (trimmedCondition) {
        notesText = trimmedCondition + (notesText ? '\n' + notesText : '');
      }

      const nextMaintenanceDate =
        (($form.nextMaintenanceDate as string | null) ?? '').trim() || null;

      await commands.logMaintenance({
        ownedRollingStockId: $form.selectedLocoId as string,
        datePerformed: $form.datePerformed as string,
        maintenanceType: $form.maintenanceType as MaintenanceType | null,
        notes: notesText || null,
        nextMaintenanceDate,
        sparePart: spareProduct && {
          spareProductId: spareProduct.id,
          quantity: $form.sparePieces as number
        }
      });

      toaster.success({
        id: crypto.randomUUID(),
        title: m.maintenance_add_event_success(),
        duration: 3000
      });

      onSuccess?.();
      onClose();
    } catch (err) {
      error = sparePartsErrorMessage(normalizeError(err), m.maintenance_add_event_error());
      console.error('[LogMaintenanceDrawer] Submit error:', err);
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
  {:else if loadFailed}
    <DrawerLoadError onRetry={() => void loadVehicles()} />
  {:else}
    <form bind:this={formEl} onsubmit={handleSubmit} class="space-y-5">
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
        {#if isLoadingRs}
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
            value={($form.selectedLocoId as string | null) ?? ''}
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
      {#if ($form.selectedLocoId as string | null) !== null}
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
            <input
              id="date-performed"
              type="date"
              max={getTodayLocal()}
              class="flex h-10 w-full rounded-md border border-border bg-card px-3 py-2 font-mono text-sm text-foreground ring-offset-background transition-all focus:border-primary/50 focus:ring-2 focus:ring-ring focus:outline-none {$errors.datePerformed
                ? 'border-destructive'
                : ''}"
              value={$form.datePerformed as string}
              oninput={(e) => ($form.datePerformed = (e.target as HTMLInputElement).value)}
            />
            {#if $errors.datePerformed?.[0]}
              <p class="text-xs text-destructive">{$errors.datePerformed[0]}</p>
            {/if}
          </div>

          <div class="space-y-2">
            <label
              for="next-maintenance-date"
              class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
            >
              {m.maintenance_schedule_next_date_label()}
            </label>
            <input
              id="next-maintenance-date"
              type="date"
              class="flex h-10 w-full rounded-md border border-border bg-card px-3 py-2 font-mono text-sm text-foreground ring-offset-background transition-all focus:border-primary/50 focus:ring-2 focus:ring-ring focus:outline-none"
              min={$form.datePerformed as string}
              value={($form.nextMaintenanceDate as string | null) ?? ''}
              oninput={(e) => {
                const value = (e.target as HTMLInputElement).value;
                $form.nextMaintenanceDate = value || null;
              }}
            />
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
              value={($form.maintenanceType as string | null) ?? ''}
              onchange={(e) => {
                const v = (e.target as HTMLSelectElement).value;
                $form.maintenanceType = v || null;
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
            {#if sparePartsFailed}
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
                        stock: spareProduct.stock - ($form.sparePieces as number)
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
        disabled={loadFailed || missingPieces > 0}
      />
    {/if}
  {/snippet}
</DrawerShell>
