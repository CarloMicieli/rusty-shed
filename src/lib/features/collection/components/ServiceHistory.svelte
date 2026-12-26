<script lang="ts">
  import type { CollectionItemView, MaintenanceCardView } from '#lib/bindings.ts';
  import DisclosureSection from '#lib/components/DisclosureSection.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { getMaintenanceTypes } from '#lib/features/maintenance/utils/maintenanceTypes.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    item: CollectionItemView;
    /** One per vehicle that has been serviced or scheduled */
    cards: MaintenanceCardView[];
    failed?: boolean;
  }

  const { item, cards, failed = false }: Props = $props();

  const INITIAL_COUNT = 5;
  let showAll = $state(false);

  // With several vehicles in the box, every service says which one it was for
  function vehicleName(ownedRollingStockId: string): string | null {
    if (item.rollingStocks.length < 2) return null;
    const vehicle = item.rollingStocks.find((rs) => rs.id === ownedRollingStockId);
    return vehicle?.roadNumber ?? vehicle?.series ?? null;
  }

  // ISO dates sort correctly as text
  const services = $derived(
    cards
      .flatMap((card) =>
        card.events.map((event) => ({ ...event, vehicle: vehicleName(card.ownedRollingStockId) }))
      )
      .sort((a, b) => b.datePerformed.localeCompare(a.datePerformed))
  );
  const visibleServices = $derived(showAll ? services : services.slice(0, INITIAL_COUNT));

  const lastDate = $derived(
    cards
      .flatMap((card) => [card.lastMaintenanceDate, ...card.events.map((e) => e.datePerformed)])
      .filter((date) => date !== null)
      .sort()
      .at(-1)
  );
  const nextDate = $derived(
    cards
      .map((card) => card.nextMaintenanceDate)
      .filter((date) => date !== null)
      .sort()
      .at(0)
  );

  const summary = $derived.by(() => {
    if (failed) return m.model_service_history_error();
    return lastDate
      ? m.model_service_history_last({ date: regionalManager.formatDate(lastDate) })
      : m.maintenance_card_no_last_maintenance();
  });

  const typeLabels = $derived(new Map(getMaintenanceTypes().map((t) => [t.value, t.label])));
</script>

<section class="rounded-lg border border-border bg-card px-4 py-1">
  <DisclosureSection title={m.maintenance_title()} {summary}>
    {#if failed}
      <p class="text-sm text-muted-foreground">{m.model_service_history_error()}</p>
    {:else}
      {#if nextDate}
        <p class="mb-2 text-sm text-muted-foreground">
          {m.model_service_history_next({ date: regionalManager.formatDate(nextDate) })}
        </p>
      {/if}
      {#if services.length === 0}
        <p class="text-sm text-muted-foreground">{m.maintenance_no_events()}</p>
      {:else}
        <ul class="divide-y divide-border text-sm">
          {#each visibleServices as service (service.id)}
            <li class="py-2">
              <div class="flex justify-between gap-4">
                <span class="min-w-0 text-foreground">
                  {(service.maintenanceType && typeLabels.get(service.maintenanceType)) ??
                    m.maintenance_type_other()}
                </span>
                <time datetime={service.datePerformed} class="shrink-0 text-muted-foreground">
                  {regionalManager.formatDate(service.datePerformed)}
                </time>
              </div>
              {#if service.vehicle}
                <p class="text-muted-foreground">{service.vehicle}</p>
              {/if}
              {#if service.notes}
                <p class="break-words whitespace-pre-line text-muted-foreground">{service.notes}</p>
              {/if}
            </li>
          {/each}
        </ul>
        {#if services.length > visibleServices.length}
          <Button variant="ghost" class="mt-1 w-full" onclick={() => (showAll = true)}>
            {m.model_service_history_show_all({ count: services.length })}
          </Button>
        {/if}
      {/if}
    {/if}
  </DisclosureSection>
</section>
