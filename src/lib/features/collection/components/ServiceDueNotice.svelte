<script lang="ts">
  import Wrench from '@lucide/svelte/icons/wrench';
  import type { CollectionItemView, MaintenanceCardView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    item: CollectionItemView;
    card: MaintenanceCardView;
    /** Receives the id of the owned vehicle to service */
    onLogService: (ownedRollingStockId: string) => void;
  }

  const { item, card, onLogService }: Props = $props();

  // With several vehicles in the box, say which one needs the work
  const vehicle = $derived.by(() => {
    if (item.rollingStocks.length < 2) return null;
    const found = item.rollingStocks.find((rs) => rs.id === card.ownedRollingStockId);
    return found?.roadNumber ?? found?.series ?? null;
  });
</script>

<div
  class="flex flex-wrap items-center gap-x-4 gap-y-3 rounded-lg border border-primary/40 bg-primary/10 p-4"
>
  <Wrench
    aria-hidden="true"
    class="size-5 shrink-0 text-[color:var(--primary-text,var(--primary))]"
  />
  <div class="min-w-0 flex-1 text-sm">
    <p class="font-medium text-foreground">
      {m.model_service_due_title()}{vehicle ? ` · ${vehicle}` : ''}
    </p>
    <p class="text-muted-foreground">
      {card.nextMaintenanceDate
        ? m.home_service_due({ date: regionalManager.formatDate(card.nextMaintenanceDate) })
        : m.home_service_unscheduled()}
    </p>
  </div>
  <Button class="max-sm:w-full" onclick={() => onLogService(card.ownedRollingStockId)}>
    {m.collection_panel_log_service()}
  </Button>
</div>
