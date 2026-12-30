<script lang="ts">
  import { onMount } from 'svelte';
  import ClipboardPlus from '@lucide/svelte/icons/clipboard-plus';
  import Wrench from '@lucide/svelte/icons/wrench';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button, HeaderAction, PageHeader, Skeleton } from '#lib/components/index.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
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

  const drawers = getGlobalDrawers();

  const groups = $derived(groupMaintenance(maintenanceState.cards, collectionState.rawItems));
  const hasEntries = $derived(Object.values(groups).some((entries) => entries.length > 0));
  // A reload after logging a service keeps the list on screen
  const isLoading = $derived(maintenanceState.isLoading && !maintenanceState.hasCards);

  let showAddCardModal = $state(false);

  onMount(() => {
    void maintenanceState.loadCards();
    return drawers.onSaved('service', () => void maintenanceState.loadCards());
  });
</script>

<svelte:head>
  <title>{m.maintenance_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m.maintenance_title()}
      subtitle={m.app_nav_group_workshop()}
      description={m.maintenance_subtitle()}
    >
      {#snippet actions()}
        {#if hasEntries}
          <div class="flex items-center gap-1">
            <HeaderAction
              label={m.collection_panel_log_service()}
              icon={Wrench}
              onclick={() => drawers.logMaintenance()}
            />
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

  <div class="lg:pt-6">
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
