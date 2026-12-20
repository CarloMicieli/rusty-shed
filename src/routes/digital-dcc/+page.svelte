<script lang="ts">
  import { onMount } from 'svelte';
  import Cpu from '@lucide/svelte/icons/cpu';
  import Microchip from '@lucide/svelte/icons/microchip';
  import { Button, Input, PageHeader, Skeleton } from '$lib/components';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import * as AlertDialog from '$lib/components/ui/alert-dialog';
  import DecoderDrawer from '$lib/features/digital-roster/components/DecoderDrawer.svelte';
  import DigitalRosterTable from '$lib/features/digital-roster/components/DigitalRosterTable.svelte';
  import { DigitalRosterState } from '$lib/features/digital-roster/DigitalRosterState.svelte';
  import {
    findAddressOwner,
    type DigitalVehicle
  } from '$lib/features/digital-roster/utils/digital-vehicles';
  import * as m from '$lib/paraglide/messages.js';
  import { toaster } from '$lib/toaster';

  const roster = new DigitalRosterState();

  /** The open drawer; without a vehicle, the user chooses one in it */
  let drawer = $state.raw<{ vehicle: DigitalVehicle | null } | null>(null);
  let toRemove = $state.raw<DigitalVehicle | null>(null);

  const duplicates = $derived(
    new Set(
      roster.vehicles
        .filter((vehicle) => findAddressOwner(roster.vehicles, vehicle.address, vehicle.id))
        .map((vehicle) => vehicle.id)
    )
  );

  onMount(() => {
    void roster.load();
  });

  async function handleRemove() {
    const vehicle = toRemove;
    toRemove = null;
    if (!vehicle) return;
    try {
      await roster.removeDecoder(vehicle);
      toaster.success({ title: m.digital_roster_success_removed(), duration: 3000 });
    } catch (err) {
      console.error('[DigitalRoster] Failed to remove the decoder:', err);
      toaster.error({ title: m.digital_roster_error_remove() });
    }
  }
</script>

<svelte:head>
  <title>{m.app_digital_roster()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.app_digital_roster()}
      subtitle={m.app_nav_group_workshop()}
      description={m.digital_roster_subtitle()}
    >
      {#snippet actions()}
        {#if !roster.isEmpty && roster.candidates.length > 0}
          <Button
            variant="rusty"
            class="h-11 md:h-9"
            aria-label={m.digital_roster_install_decoder()}
            onclick={() => (drawer = { vehicle: null })}
          >
            <Cpu size={18} aria-hidden="true" />
            <span class="md:hidden">{m.digital_roster_install()}</span>
            <span class="hidden md:inline">{m.digital_roster_install_decoder()}</span>
          </Button>
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 pt-6">
    {#if roster.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.digital_roster_error_load()}</p>
        <p class="text-sm text-muted-foreground">{roster.error}</p>
        <Button variant="outline" onclick={() => void roster.load()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if !roster.hasLoaded}
      <div class="space-y-3" role="status" aria-label={m.digital_roster_loading()}>
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if roster.isEmpty}
      <EmptyState
        icon={Microchip}
        title={m.digital_roster_empty()}
        description={m.digital_roster_empty_message()}
        ctaLabel={roster.candidates.length > 0 ? m.digital_roster_install_decoder() : undefined}
        onCta={() => (drawer = { vehicle: null })}
      />
    {:else}
      <div class="flex flex-col gap-x-6 gap-y-4 md:flex-row md:items-center">
        <Input
          type="search"
          class="h-11 w-full md:h-9 md:max-w-xl"
          aria-label={m.digital_roster_filter_placeholder()}
          placeholder={m.digital_roster_filter_placeholder()}
          bind:value={roster.query}
        />
        {#if roster.summary}
          <div class="space-y-1.5 md:ml-auto md:w-64">
            <p class="text-sm text-muted-foreground">
              {m.digital_roster_summary({
                digital: roster.summary.digital_count,
                total: roster.summary.total_non_dummy
              })}
            </p>
            <div class="h-1.5 overflow-hidden rounded-full bg-muted" aria-hidden="true">
              <div
                class="h-full rounded-full bg-primary"
                style:width="{roster.summary.percentage}%"
              ></div>
            </div>
          </div>
        {/if}
      </div>

      {#if roster.groups.length > 0}
        <DigitalRosterTable
          groups={roster.groups}
          {duplicates}
          onSetUp={(vehicle) => (drawer = { vehicle })}
          onRemove={(vehicle) => (toRemove = vehicle)}
        />
      {:else}
        <div
          class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
        >
          <p class="text-lg font-semibold">{m.depot_no_results()}</p>
          <Button variant="outline" onclick={() => (roster.query = '')}>
            {m.digital_roster_clear_filter()}
          </Button>
        </div>
      {/if}
    {/if}
  </div>
</div>

{#if drawer}
  <DecoderDrawer {roster} vehicle={drawer.vehicle} onClose={() => (drawer = null)} />
{/if}

{#if toRemove}
  <AlertDialog.Root open onOpenChange={(open) => !open && (toRemove = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.digital_roster_remove_title()}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.digital_roster_remove_description({
            vehicle: toRemove.title,
            address: String(toRemove.address)
          })}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleRemove()}>
          {m.digital_roster_remove_decoder()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
