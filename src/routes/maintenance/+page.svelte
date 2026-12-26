<script lang="ts">
  import { untrack } from 'svelte';
  import ClipboardPlus from '@lucide/svelte/icons/clipboard-plus';
  import Wrench from '@lucide/svelte/icons/wrench';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button, PageHeader, Skeleton } from '#lib/components/index.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import { getDashboardContext } from '#lib/features/dashboard/DashboardState.svelte.ts';
  import MaintenanceState, {
    setMaintenanceState
  } from '#lib/features/maintenance/MaintenanceState.svelte.ts';
  import AddMaintenanceCardModal from '#lib/features/maintenance/components/AddMaintenanceCardModal.svelte';
  import EmptyMaintenanceState from '#lib/features/maintenance/components/EmptyMaintenanceState.svelte';
  import MaintenanceCardList from '#lib/features/maintenance/components/MaintenanceCardList.svelte';
  import { groupMaintenance } from '#lib/features/maintenance/utils/maintenance-entries.ts';

  const collectionState = getCollectionContext();

  const maintenanceState = new MaintenanceState();
  setMaintenanceState(maintenanceState);

  const dashboard = getDashboardContext();
  const drawers = getGlobalDrawers();

  const groups = $derived(groupMaintenance(maintenanceState.cards, collectionState.rawItems));
  const hasEntries = $derived(Object.values(groups).some((entries) => entries.length > 0));
  // A reload after logging a service keeps the list on screen
  const isLoading = $derived(maintenanceState.isLoading && !maintenanceState.hasCards);

  let showAddCardModal = $state(false);

  // The layout reloads the due list after a service is logged, from here or from the Add menu,
  // so a new list is the signal that the cards may have changed too
  $effect(() => {
    void dashboard.dueMaintenance;
    untrack(() => void maintenanceState.loadCards());
  });
</script>

<svelte:head>
  <title>{m.maintenance_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.maintenance_title()}
      subtitle={m.app_nav_group_workshop()}
      description={m.maintenance_subtitle()}
    >
      {#snippet actions()}
        {#if hasEntries}
          <div class="flex items-center gap-1">
            <Button
              variant="rusty"
              class="h-11 md:h-9"
              aria-label={m.collection_panel_log_service()}
              onclick={() => drawers.logMaintenance()}
            >
              <Wrench size={18} aria-hidden="true" />
              <!-- The full label leaves no room for the menu on phones in some languages -->
              <span class="md:hidden">{m.home_log_service()}</span>
              <span class="hidden md:inline">{m.collection_panel_log_service()}</span>
            </Button>
            <ActionMenu
              label={m.maintenance_more_actions()}
              actions={[
                {
                  label: m.maintenance_add_card_button(),
                  icon: ClipboardPlus,
                  onSelect: () => (showAddCardModal = true)
                }
              ]}
            />
          </div>
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="pt-6">
    {#if isLoading}
      <div class="space-y-3" role="status" aria-label={m.maintenance_loading()}>
        {#each { length: 4 }, i (i)}
          <Skeleton class="h-20 w-full" />
        {/each}
      </div>
    {:else if maintenanceState.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.maintenance_error_load()}</p>
        <p class="text-sm text-muted-foreground">{maintenanceState.error}</p>
        <Button variant="outline" onclick={() => void maintenanceState.retry()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if hasEntries}
      <MaintenanceCardList {groups} onLogService={drawers.logMaintenance} />
    {:else}
      <EmptyMaintenanceState onCreate={() => (showAddCardModal = true)} />
    {/if}
  </div>
</div>

{#if showAddCardModal}
  <AddMaintenanceCardModal open onClose={() => (showAddCardModal = false)} />
{/if}
