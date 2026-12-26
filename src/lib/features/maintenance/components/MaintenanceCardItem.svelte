<script lang="ts">
  import { resolve } from '$app/paths';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { isDue, type MaintenanceEntry } from '../utils/maintenance-entries';

  interface Props {
    entry: MaintenanceEntry;
    /** Receives the id of the owned vehicle to service */
    onLogService: (ownedRollingStockId: string) => void;
  }

  const { entry, onLogService }: Props = $props();

  const card = $derived(entry.card);
  const due = $derived(isDue(card));
  const lastService = $derived(
    card.lastMaintenanceDate
      ? m.model_service_history_last({ date: regionalManager.formatDate(card.lastMaintenanceDate) })
      : m.maintenance_card_no_last_maintenance()
  );
</script>

<li class="relative flex items-center gap-4 py-3 transition-colors hover:bg-muted/40">
  {#if entry.item}
    <ModelThumbnail
      modelId={entry.item.railwayModel.railwayModelId}
      class="shrink-0 sm:h-14 sm:w-20"
    />
  {:else}
    <div
      class="flex h-11 w-16 shrink-0 items-center justify-center rounded-sm bg-muted text-muted-foreground sm:h-14 sm:w-20"
    >
      <TrainFront class="size-1/3" aria-hidden="true" />
    </div>
  {/if}

  <div class="min-w-0 flex-1 text-sm">
    <!-- The link covers the row, so all of it opens the vehicle except the button -->
    <a
      href={resolve(`maintenance/${encodeURIComponent(card.id)}`)}
      class="line-clamp-2 text-base font-medium text-foreground outline-none after:absolute after:inset-0 focus-visible:after:ring-2 focus-visible:after:ring-ring"
    >
      {entry.title}
    </a>
    {#if entry.vehicle}
      <p class="truncate font-mono text-foreground">{entry.vehicle}</p>
    {/if}
    <p class="text-muted-foreground">
      {#if card.nextMaintenanceDate}
        <span class={[due && 'font-medium text-[color:var(--primary-text,var(--primary))]']}>
          {m.maintenance_due_on({ date: regionalManager.formatDate(card.nextMaintenanceDate) })}
        </span>
        ·
      {/if}
      {lastService}
    </p>
  </div>

  <Button
    variant="outline"
    class="relative z-10 h-11 shrink-0 md:h-9"
    aria-label={`${m.collection_panel_log_service()}: ${entry.title}`}
    onclick={() => onLogService(card.ownedRollingStockId)}
  >
    {m.home_log_service()}
  </Button>
</li>
