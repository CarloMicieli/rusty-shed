<script lang="ts">
  import { untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import Wrench from '@lucide/svelte/icons/wrench';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button, Skeleton } from '#lib/components/index.ts';
  import DetailBackLink from '#lib/components/DetailBackLink.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import { getDashboardContext } from '#lib/features/dashboard/DashboardState.svelte.ts';
  import MaintenanceDetailState, {
    setMaintenanceDetailState
  } from '#lib/features/maintenance/MaintenanceDetailState.svelte.ts';
  import MaintenanceEventTimeline from '#lib/features/maintenance/components/MaintenanceEventTimeline.svelte';
  import {
    findVehicleItem,
    isDue,
    toMaintenanceEntry
  } from '#lib/features/maintenance/utils/maintenance-entries.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { toaster } from '#lib/toaster.ts';

  const collectionState = getCollectionContext();

  const maintenanceDetailState = new MaintenanceDetailState();
  setMaintenanceDetailState(maintenanceDetailState);

  const dashboard = getDashboardContext();
  const drawers = getGlobalDrawers();
  const cardId = $derived(decodeURIComponent(page.params['id'] ?? ''));
  const card = $derived(maintenanceDetailState.card);
  const entry = $derived(
    card
      ? toMaintenanceEntry(
          card,
          findVehicleItem(collectionState.rawItems, card.ownedRollingStockId)
        )
      : null
  );
  const due = $derived(card !== null && isDue(card));

  const product = $derived(
    [card?.displayInfo?.manufacturerName, card?.displayInfo?.productCode].filter(Boolean).join(' ')
  );

  const formatDate = (date: string | null | undefined, missing: string) =>
    date ? regionalManager.formatDate(date) : missing;

  async function loadCard(id: string) {
    await maintenanceDetailState.loadCard(id);
    // No card and no error: it doesn't exist any more
    if (!maintenanceDetailState.card && !maintenanceDetailState.error) {
      await goto(resolve('maintenance'));
    }
  }

  // The layout reloads the due list after a service is logged, so a new list is the signal
  // that this card may have changed too
  $effect(() => {
    void dashboard.dueMaintenance;
    const id = cardId;
    untrack(() => void loadCard(id));
  });

  async function handleDeleteEvent(eventId: string) {
    const result = await maintenanceDetailState.deleteEvent(eventId);
    if (result.ok) return;
    console.error('[MaintenanceDetail] Failed to delete service:', result.error);
    toaster.error({ title: m.maintenance_delete_service_error() });
  }
</script>

<svelte:head>
  <title>{entry ? `${entry.title} — ${m.maintenance_title()}` : m.maintenance_title()}</title>
</svelte:head>

<div class="mb-10 w-full">
  <DetailBackLink path="/maintenance" ariaLabel={m.maintenance_back()} class="mb-4" />

  {#if card && entry}
    <div class="space-y-8">
      <div class="flex items-start gap-4">
        {#if entry.item}
          <ModelThumbnail
            modelId={entry.item.railwayModel.railwayModelId}
            class="aspect-[4/3] h-auto w-28 shrink-0 rounded-lg sm:aspect-video sm:w-48"
          />
        {/if}
        <div class="min-w-0 flex-1">
          <h1 class="text-2xl font-bold text-foreground">{entry.title}</h1>
          {#if entry.vehicle}
            <p class="font-mono text-foreground">{entry.vehicle}</p>
          {/if}
          {#if product && product !== entry.title}
            <p class="text-sm text-muted-foreground">{product}</p>
          {/if}
          {#if entry.item}
            <a
              href={resolve(`collection/${entry.item.id.split(':').pop()}`)}
              class="mt-1 inline-flex min-h-11 items-center text-sm font-medium text-[color:var(--primary-text,var(--primary))] hover:underline md:min-h-0"
            >
              {m.maintenance_open_model()}
            </a>
          {/if}
        </div>
      </div>

      <div
        class={[
          'flex flex-wrap items-center gap-x-12 gap-y-4 rounded-lg border p-4',
          due ? 'border-primary/40 bg-primary/10' : 'border-border bg-card'
        ]}
      >
        <dl class="flex flex-1 flex-wrap gap-x-12 gap-y-4">
          <div>
            <dt class="text-sm text-muted-foreground">{m.maintenance_next_service()}</dt>
            <dd
              class={[
                'text-xl font-semibold',
                due ? 'text-[color:var(--primary-text,var(--primary))]' : 'text-foreground'
              ]}
            >
              {formatDate(card.nextMaintenanceDate, m.home_service_unscheduled())}
            </dd>
          </div>
          <div>
            <dt class="text-sm text-muted-foreground">{m.maintenance_card_last_maintenance()}</dt>
            <dd class="text-xl font-semibold text-foreground">
              {formatDate(card.lastMaintenanceDate, m.maintenance_card_no_last_maintenance())}
            </dd>
          </div>
        </dl>
        <Button
          class="h-11 max-sm:w-full md:h-9"
          onclick={() => drawers.logMaintenance(card.ownedRollingStockId)}
        >
          <Wrench aria-hidden="true" />
          {m.collection_panel_log_service()}
        </Button>
        {#if !card.nextMaintenanceDate}
          <p class="w-full text-sm text-muted-foreground">
            {m.maintenance_schedule_missing_due_hint()}
          </p>
        {/if}
      </div>

      <section aria-labelledby="maintenance-history">
        <h2 id="maintenance-history" class="mb-2 text-xl font-semibold">
          {m.maintenance_history_title()}
        </h2>
        <MaintenanceEventTimeline
          events={card.events}
          onDeleteEvent={(id) => void handleDeleteEvent(id)}
        />
      </section>
    </div>
  {:else if maintenanceDetailState.error}
    <div
      class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
      role="alert"
    >
      <p class="font-semibold text-destructive">{m.maintenance_error_load()}</p>
      <p class="text-sm text-muted-foreground">{maintenanceDetailState.error}</p>
      <Button variant="outline" onclick={() => void loadCard(cardId)}>
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {:else}
    <div class="space-y-4" role="status" aria-label={m.maintenance_loading()}>
      <Skeleton class="h-28 w-full" />
      <Skeleton class="h-20 w-full" />
    </div>
  {/if}
</div>
