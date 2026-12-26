<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { MaintenanceCardEventView } from '#lib/bindings.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getMaintenanceTypes } from '../utils/maintenanceTypes';

  interface Props {
    events: MaintenanceCardEventView[];
    onDeleteEvent?: (id: string) => void;
  }

  const { events, onDeleteEvent }: Props = $props();

  let toDelete = $state.raw<MaintenanceCardEventView | null>(null);

  // ISO dates sort correctly as text
  const sorted = $derived(
    [...events].sort((a, b) => b.datePerformed.localeCompare(a.datePerformed))
  );
  const typeLabels = $derived(new Map(getMaintenanceTypes().map((t) => [t.value, t.label])));

  const typeLabel = (event: MaintenanceCardEventView): string =>
    (event.maintenanceType && typeLabels.get(event.maintenanceType)) ?? m.maintenance_type_other();

  function handleConfirm() {
    const event = toDelete;
    toDelete = null;
    if (event) onDeleteEvent?.(event.id);
  }
</script>

{#if sorted.length === 0}
  <p class="text-muted-foreground">{m.maintenance_no_events()}</p>
{:else}
  <ul class="divide-y divide-border border-y border-border">
    {#each sorted as event (event.id)}
      {const date = $derived(regionalManager.formatDate(event.datePerformed))}
      <li class="flex items-start gap-4 py-3">
        <div class="min-w-0 flex-1 text-sm">
          <p class="text-base font-medium text-foreground">{typeLabel(event)}</p>
          <time datetime={event.datePerformed} class="text-muted-foreground">{date}</time>
          {#if event.sparePart}
            <p class="mt-1 wrap-anywhere text-foreground">
              {m.maintenance_event_spare_part({
                quantity: event.sparePart.quantity,
                item: event.sparePart.name
              })}
            </p>
          {/if}
          {#if event.notes}
            <p class="mt-1 break-words whitespace-pre-line text-foreground">{event.notes}</p>
          {/if}
        </div>
        {#if onDeleteEvent}
          <Button
            variant="ghost"
            size="icon"
            class="size-11 shrink-0 text-muted-foreground hover:text-destructive md:size-9"
            aria-label={`${m.common_delete()}: ${typeLabel(event)}, ${date}`}
            onclick={() => (toDelete = event)}
          >
            <Trash2 size={18} aria-hidden="true" />
          </Button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

{#if toDelete}
  <AlertDialog.Root open onOpenChange={(open) => !open && (toDelete = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.maintenance_delete_service_title()}</AlertDialog.Title>
        <AlertDialog.Description>
          {typeLabel(toDelete)} · {regionalManager.formatDate(toDelete.datePerformed)}
          {#if toDelete.sparePart}
            <br />
            {m.maintenance_delete_service_returns({
              quantity: toDelete.sparePart.quantity,
              item: toDelete.sparePart.name
            })}
          {/if}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={handleConfirm}>{m.common_delete()}</AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
