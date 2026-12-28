<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import Copy from '@lucide/svelte/icons/copy';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type {
    FormationElementView,
    FormationSource,
    MatchOutcome,
    RemovedElement
  } from '#lib/bindings.ts';
  import { Button, EmptyState, Skeleton } from '#lib/components/index.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import DetailBackLink from '#lib/components/DetailBackLink.svelte';
  import RichTextEditor from '#lib/components/RichTextEditor.svelte';
  import AddVehicleDrawer from '#lib/features/train-formations/components/AddVehicleDrawer.svelte';
  import AssignModelDrawer from '#lib/features/train-formations/components/AssignModelDrawer.svelte';
  import ConfirmDeleteDialog from '#lib/features/train-formations/components/ConfirmDeleteDialog.svelte';
  import DuplicateFormationDialog from '#lib/features/train-formations/components/DuplicateFormationDialog.svelte';
  import FormationDrawer from '#lib/features/train-formations/components/FormationDrawer.svelte';
  import PeriodWarning from '#lib/features/train-formations/components/PeriodWarning.svelte';
  import PlaceDetailsDrawer from '#lib/features/train-formations/components/PlaceDetailsDrawer.svelte';
  import SourceDrawer from '#lib/features/train-formations/components/SourceDrawer.svelte';
  import SourceList from '#lib/features/train-formations/components/SourceList.svelte';
  import TrainStrip from '#lib/features/train-formations/components/TrainStrip.svelte';
  import WagonLoadsDrawer from '#lib/features/train-formations/components/WagonLoadsDrawer.svelte';
  import VehicleList from '#lib/features/train-formations/components/VehicleList.svelte';
  import { toggledTractionOverride } from '#lib/features/train-formations/domain/traction.ts';
  import { TrainFormationState } from '#lib/features/train-formations/TrainFormationState.svelte.ts';
  import { categoryName } from '#lib/features/train-formations/utils/category-name.ts';
  import {
    epochWarning,
    yearsWarning
  } from '#lib/features/train-formations/utils/formation-period.ts';
  import {
    yearRange,
    routeLabel
  } from '#lib/features/train-formations/utils/formation-vehicles.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  const UNDO_MS = 10_000;

  const formations = new TrainFormationState();

  let isEditing = $state(false);
  /** The open drawer, with the vehicle to add others after; without one, they go to the end */
  let adding = $state.raw<{ after: FormationElementView | null } | null>(null);
  let isDuplicating = $state(false);
  let isDeleting = $state(false);
  let toDescribe = $state.raw<FormationElementView | null>(null);
  let toLoad = $state.raw<FormationElementView | null>(null);
  let toAssign = $state.raw<FormationElementView | null>(null);
  /** The open drawer, with the source to edit; without one, it adds another */
  let editedSource = $state.raw<{ source: FormationSource | null } | null>(null);
  let sourceToDelete = $state.raw<FormationSource | null>(null);
  /** Stays as chosen the next time that a model is assigned here */
  let continuesAssigning = $state(false);

  const id = $derived(decodeURIComponent(page.params['id'] ?? ''));
  const formation = $derived(formations.detail);
  const details = $derived(
    formation
      ? [
          formation.category && categoryName(formation.category),
          formation.epoch,
          yearRange(formation)
        ]
          .filter(Boolean)
          .join(' · ')
      : ''
  );
  const route = $derived(formation && routeLabel(formation.route));
  const ownedCount = $derived(
    formation?.elements.filter((element) => element.assigned_vehicle).length ?? 0
  );

  const countOf = (outcome: MatchOutcome) =>
    formation?.elements.filter(
      ({ assigned_vehicle }) => assigned_vehicle?.comparison.outcome === outcome
    ).length ?? 0;
  /** How many of the models are the right ones, and how many only stand in for them */
  const matchSummary = $derived.by(() => {
    if (ownedCount === 0) return '';
    const substitutes = countOf('SUBSTITUTE');
    const unknown = countOf('UNKNOWN');
    const ofOtherTimes =
      formation?.elements.filter(
        ({ assigned_vehicle }) => epochWarning(assigned_vehicle?.epoch, formation) !== null
      ).length ?? 0;
    return [
      m.formations_match_summary({ count: countOf('MEETS') }),
      substitutes > 0 && m.formations_substitute_summary({ count: substitutes }),
      unknown > 0 && m.formations_not_certain_summary({ count: unknown }),
      ofOtherTimes > 0 && m.formations_epoch_summary({ count: ofOtherTimes })
    ]
      .filter(Boolean)
      .join(' · ');
  });

  $effect(() => {
    const formationId = id;
    untrack(() => void formations.loadDetail(formationId));
  });

  onMount(() => {
    void formations.loadCategories();
  });

  /** Tells why a change without a form failed, or that what is on screen is out of date */
  async function report(change: Promise<SafeResult<unknown>>): Promise<boolean> {
    const result = await change;
    const error = result.ok ? formations.detailError : result.error;
    if (error) toaster.error(getErrorMessage(error));
    return result.ok;
  }

  /** The button that opened the drawer is gone once the place has a model: its menu is still there */
  async function closeAssign(elementId: string) {
    toAssign = null;
    await tick();
    if (document.activeElement !== document.body) return;
    document
      .querySelector<HTMLElement>(`[data-place="${CSS.escape(elementId)}"] [aria-haspopup="menu"]`)
      ?.focus();
  }

  async function removeVehicle(element: FormationElementView) {
    const change = formations.removeElement(element.id);
    await report(change);
    const result = await change;
    if (!result.ok) return;
    toaster.success(m.formations_element_removed(), undoOf(result.data));
  }

  /** The button of a notification that puts a vehicle back, with time to find it */
  function undoOf(removed: RemovedElement) {
    return {
      action: { label: m.formations_undo(), onClick: () => void restoreVehicle(removed) },
      duration: UNDO_MS
    };
  }

  async function restoreVehicle(removed: RemovedElement) {
    const result = await formations.restoreElement(removed);
    if (result.ok) toaster.success(m.formations_element_restored());
    // Its model may have another place by now, which the user can free to try again
    else toaster.error(getErrorMessage(result.error), undoOf(removed));
  }

  async function saveNotes(notes: string) {
    if (!formation) return;
    const saved = await report(
      formations.update(formation.id, {
        name: null,
        category_id: formation.category?.id ?? null,
        start_year: formation.start_year,
        end_year: formation.end_year,
        epoch: formation.epoch,
        notes: notes.trim() || null,
        route: formation.route
      })
    );
    // The editor stays open, with the text, when saving is rejected
    if (!saved) throw new Error('The notes were not saved');
  }

  async function openSource(source: FormationSource) {
    const result = await formations.openSource(source.id);
    if (!result.ok) toaster.error(getErrorMessage(result.error));
  }

  async function deleteSource() {
    const source = sourceToDelete;
    sourceToDelete = null;
    if (source) await report(formations.deleteSource(source.id));
  }

  function askToDuplicate() {
    // Without models there is nothing to choose
    if (ownedCount > 0) isDuplicating = true;
    else void duplicate(false);
  }

  async function duplicate(withModels: boolean) {
    isDuplicating = false;
    if (!formation) return;
    const result = await formations.duplicate(formation.id, withModels);
    if (!result.ok) {
      toaster.error(getErrorMessage(result.error));
      return;
    }
    toaster.success(m.formations_duplicated({ name: result.data.name }));
    await goto(resolve(`train-formations/${encodeURIComponent(result.data.id)}`));
  }

  async function handleDelete() {
    isDeleting = false;
    if (formation && (await report(formations.delete(formation.id)))) {
      await goto(resolve('train-formations'));
    }
  }
</script>

<svelte:head>
  <title>
    {formation ? `${formation.name} — ${m.formations_page_title()}` : m.formations_page_title()}
  </title>
</svelte:head>

<div class="mb-10 w-full">
  <DetailBackLink path="/train-formations" ariaLabel={m.formations_back()} class="mb-4" />

  {#if formation}
    <div class="space-y-8">
      <div class="flex flex-wrap items-center gap-x-4 gap-y-3">
        <div class="min-w-0 basis-full wrap-anywhere sm:flex-1 sm:basis-0">
          <h1 class="text-2xl font-bold text-foreground lg:text-3xl">{formation.name}</h1>
          {#if details}<p class="text-muted-foreground">{details}</p>{/if}
          {#if route}<p class="text-muted-foreground">{route}</p>{/if}
          <PeriodWarning text={yearsWarning(formation)} />
        </div>
        <div class="flex items-center gap-2">
          {#if formation.elements.length > 0}
            <Button variant="rusty" class="h-11 md:h-9" onclick={() => (adding = { after: null })}>
              <Plus size={18} aria-hidden="true" />
              {m.formations_add_vehicle()}
            </Button>
          {/if}
          <ActionMenu
            label={m.maintenance_more_actions()}
            actions={[
              {
                label: m.formations_edit_formation(),
                icon: Pencil,
                onSelect: () => (isEditing = true)
              },
              {
                label: m.formations_duplicate_formation(),
                icon: Copy,
                onSelect: askToDuplicate
              },
              {
                label: m.formations_delete_formation(),
                icon: Trash2,
                destructive: true,
                onSelect: () => (isDeleting = true)
              }
            ]}
          />
        </div>
      </div>

      {#if formation.elements.length === 0}
        <EmptyState
          icon={TrainFront}
          ctaIcon={Plus}
          title={m.formations_no_vehicles()}
          description={m.formations_no_vehicles_hint()}
          ctaLabel={m.formations_add_vehicle()}
          onCta={() => (adding = { after: null })}
        />
      {:else}
        <section aria-labelledby="formation-vehicles">
          <div class="mb-4 flex flex-wrap items-baseline gap-x-4">
            <h2 id="formation-vehicles" class="text-xl font-semibold">
              {m.formations_vehicles()}
            </h2>
            <p class="text-sm text-muted-foreground">
              {m.formations_owned_summary({
                owned: ownedCount,
                total: formation.elements.length
              })}
            </p>
            {#if matchSummary}
              <p class="text-sm text-muted-foreground">{matchSummary}</p>
            {/if}
            {#if !formations.hasTraction}
              <p class="text-sm font-medium text-[color:var(--primary-text,var(--primary))]">
                {m.formations_no_traction()}
              </p>
            {/if}
          </div>
          <TrainStrip elements={formation.elements} />
          <VehicleList
            elements={formation.elements}
            period={formation}
            onAddAfter={(element) => (adding = { after: element })}
            onReorder={(elements) =>
              void report(formations.reorderElements(formation.id, elements))}
            onAssign={(element) => (toAssign = element)}
            onUnassign={(element) =>
              void report(
                formations.assignRollingStock(element.id, { owned_rolling_stock_id: null })
              )}
            onMatchRule={(element, rule) => void report(formations.setMatchRule(element.id, rule))}
            onEditDetails={(element) => (toDescribe = element)}
            onEditLoads={(element) => (toLoad = element)}
            onToggleTraction={(element) =>
              void report(
                formations.setTractionOverride(element.id, toggledTractionOverride(element))
              )}
            onRemove={(element) => void removeVehicle(element)}
          />
        </section>
      {/if}

      <section aria-labelledby="formation-notes">
        <h2 id="formation-notes" class="mb-2 text-xl font-semibold">
          {m.formations_form_notes_label()}
        </h2>
        <RichTextEditor
          value={formation.notes ?? null}
          editable
          placeholder={m.formations_notes_placeholder()}
          onSave={saveNotes}
        />
      </section>

      <SourceList
        sources={formation.sources}
        onAdd={() => (editedSource = { source: null })}
        onOpen={(source) => void openSource(source)}
        onEdit={(source) => (editedSource = { source })}
        onDelete={(source) => (sourceToDelete = source)}
      />
    </div>
  {:else if formations.isDetailMissing}
    <EmptyState
      icon={TrainFront}
      ctaIcon={ChevronLeft}
      title={m.formations_not_found()}
      description={m.formations_not_found_message()}
      ctaLabel={m.formations_not_found_back()}
      onCta={() => void goto(resolve('train-formations'))}
    />
  {:else if formations.detailError}
    <div
      class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
      role="alert"
    >
      <p class="font-semibold text-destructive">{m.formations_error_load()}</p>
      <p class="text-sm text-muted-foreground">{getErrorMessage(formations.detailError)}</p>
      <Button
        variant="outline"
        disabled={formations.isDetailLoading}
        onclick={() => void formations.loadDetail(id)}
      >
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {:else}
    <div class="space-y-4" role="status" aria-label={m.app_loading()}>
      <Skeleton class="h-14 w-full" />
      <Skeleton class="h-40 w-full" />
    </div>
  {/if}
</div>

{#if formation}
  {#if isEditing}
    <FormationDrawer
      categories={formations.categories}
      {formation}
      onSave={(args) => formations.update(formation.id, args)}
      onClose={() => (isEditing = false)}
    />
  {/if}
  {#if adding}
    <AddVehicleDrawer
      {formations}
      elements={formation.elements}
      after={adding.after}
      onAdd={(args) => formations.addElement(formation.id, args)}
      onClose={() => (adding = null)}
    />
  {/if}
  {#if toAssign}
    {const element = $derived(toAssign)}
    <AssignModelDrawer
      {element}
      elements={formation.elements}
      period={formation}
      loadCandidates={() => formations.loadCandidates(element.id)}
      onAssign={(vehicleId) =>
        formations.assignRollingStock(element.id, { owned_rolling_stock_id: vehicleId })}
      onMove={(vehicleId) => formations.moveRollingStock(element.id, vehicleId)}
      bind:continues={continuesAssigning}
      onNext={(place) => (toAssign = place)}
      onClose={() => void closeAssign(element.id)}
    />
  {/if}
  {#if toDescribe}
    {const element = $derived(toDescribe)}
    <PlaceDetailsDrawer
      {element}
      onSave={(args) => formations.setPlaceDetails(element.id, args)}
      onClose={() => (toDescribe = null)}
    />
  {/if}
  {#if editedSource}
    {const source = $derived(editedSource.source)}
    <SourceDrawer
      formationName={formation.name}
      {source}
      onSave={(args) =>
        source
          ? formations.updateSource(source.id, args)
          : formations.addSource(formation.id, args)}
      onClose={() => (editedSource = null)}
    />
  {/if}
  {#if sourceToDelete}
    <ConfirmDeleteDialog
      title={m.formations_delete_source()}
      description={m.settings_library_delete_confirm_message({ name: sourceToDelete.title })}
      onConfirm={() => void deleteSource()}
      onClose={() => (sourceToDelete = null)}
    />
  {/if}
  {#if isDuplicating}
    <DuplicateFormationDialog
      name={formation.name}
      onChoose={(withModels) => void duplicate(withModels)}
      onClose={() => (isDuplicating = false)}
    />
  {/if}
  {#if toLoad}
    {const element = $derived(toLoad)}
    <WagonLoadsDrawer
      {element}
      onSave={(args) => formations.setWagonLoads(element.id, args)}
      onClose={() => (toLoad = null)}
    />
  {/if}
  {#if isDeleting}
    <ConfirmDeleteDialog
      title={m.formations_delete_formation()}
      description={m.formations_delete_description({ name: formation.name })}
      onConfirm={() => void handleDelete()}
      onClose={() => (isDeleting = false)}
    />
  {/if}
{/if}
