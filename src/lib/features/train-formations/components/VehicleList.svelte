<script lang="ts">
  import { fromAction } from 'svelte/attachments';
  import { resolve } from '$app/paths';
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Container from '@lucide/svelte/icons/container';
  import ClipboardList from '@lucide/svelte/icons/clipboard-list';
  import Crosshair from '@lucide/svelte/icons/crosshair';
  import GripVertical from '@lucide/svelte/icons/grip-vertical';
  import Layers from '@lucide/svelte/icons/layers';
  import ListPlus from '@lucide/svelte/icons/list-plus';
  import Link2 from '@lucide/svelte/icons/link-2';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Unlink from '@lucide/svelte/icons/unlink';
  import Zap from '@lucide/svelte/icons/zap';
  import { flip } from 'svelte/animate';
  import { dragHandle, dragHandleZone, type DndEvent } from 'svelte-dnd-action';
  import type { FormationElementView, MatchRule } from '#lib/bindings.ts';
  import ActionMenu, { type MenuAction } from '#lib/components/ActionMenu.svelte';
  import { Button } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { isTractionSlot } from '../domain/traction';
  import { assignedVehicleLabel, moveItem, prototypeDetails } from '../utils/formation-vehicles';
  import { epochWarning, type FormationPeriod } from '../utils/formation-period';
  import { acceptedFamily, placeSummary } from '../utils/vehicle-match';
  import { canHaveLoads } from '../utils/wagon-loads';
  import MatchMark from './MatchMark.svelte';
  import PeriodWarning from './PeriodWarning.svelte';
  import VehicleShape from './VehicleShape.svelte';
  import WagonLoads from './WagonLoads.svelte';

  interface Props {
    elements: FormationElementView[];
    /** When the train ran, to tell the models of another time */
    period: FormationPeriod;
    onAddAfter: (element: FormationElementView) => void;
    onReorder: (elements: FormationElementView[]) => void;
    onAssign: (element: FormationElementView) => void;
    onUnassign: (element: FormationElementView) => void;
    onMatchRule: (element: FormationElementView, rule: MatchRule) => void;
    onEditDetails: (element: FormationElementView) => void;
    onEditLoads: (element: FormationElementView) => void;
    onToggleTraction: (element: FormationElementView) => void;
    onRemove: (element: FormationElementView) => void;
  }

  const {
    elements,
    period,
    onAddAfter,
    onReorder,
    onAssign,
    onUnassign,
    onMatchRule,
    onEditDetails,
    onEditLoads,
    onToggleTraction,
    onRemove
  }: Props = $props();

  const FLIP_MS = 200;

  // Follows the drag, until the saved order comes back through the prop
  let items = $derived(elements);

  function actionsFor(element: FormationElementView, index: number): MenuAction[] {
    const move = (to: number) => () => onReorder(moveItem(elements, index, to));
    const { familyCode } = element.prototype;
    const hasModel = Boolean(element.assigned_vehicle) || element.stock_not_found;
    return [
      {
        label: hasModel ? m.formations_change_model() : m.formations_assign_model(),
        icon: Link2,
        onSelect: () => onAssign(element)
      },
      ...(hasModel
        ? [
            {
              label: m.formations_unassign_model(),
              icon: Unlink,
              onSelect: () => onUnassign(element)
            }
          ]
        : []),
      {
        label: m.formations_place_details(),
        icon: ClipboardList,
        onSelect: () => onEditDetails(element)
      },
      ...(canHaveLoads(element)
        ? [
            {
              label: m.formations_loads(),
              icon: Container,
              onSelect: () => onEditLoads(element)
            }
          ]
        : []),
      ...(acceptedFamily(element)
        ? [
            {
              label: m.formations_accept_prototype(),
              icon: Crosshair,
              onSelect: () => onMatchRule(element, 'PROTOTYPE')
            }
          ]
        : familyCode
          ? [
              {
                label: m.formations_accept_family({ family: familyCode }),
                icon: Layers,
                onSelect: () => onMatchRule(element, 'FAMILY')
              }
            ]
          : []),
      {
        label: isTractionSlot(element)
          ? m.formations_exclude_traction()
          : m.formations_include_traction(),
        icon: Zap,
        onSelect: () => onToggleTraction(element)
      },

      {
        label: m.formations_add_after(),
        icon: ListPlus,
        onSelect: () => onAddAfter(element)
      },

      ...(index > 0
        ? [
            {
              label: m.formations_move_forward(),
              icon: ArrowUp,
              onSelect: move(index - 1)
            }
          ]
        : []),

      ...(index < elements.length - 1
        ? [
            {
              label: m.formations_move_back(),
              icon: ArrowDown,
              onSelect: move(index + 1)
            }
          ]
        : []),

      {
        label: m.formations_remove_vehicle(),
        icon: Trash2,
        destructive: true,
        onSelect: () => onRemove(element)
      }
    ];
  }
</script>

<ol
  class="@container"
  aria-label={m.formations_vehicles()}
  {@attach fromAction(dragHandleZone, () => ({
    items,
    flipDurationMs: FLIP_MS,
    type: 'formation-vehicle',
    dropTargetStyle: {},
    // Its instructions are in English only; the menu moves vehicles without dragging
    autoAriaDisabled: true
  }))}
  onconsider={(event: CustomEvent<DndEvent<FormationElementView>>) => (items = event.detail.items)}
  onfinalize={(event: CustomEvent<DndEvent<FormationElementView>>) => {
    items = event.detail.items;
    onReorder(items);
  }}
>
  {#each items as element, index (element.id)}
    {const series = $derived(element.prototype.seriesCode)}
    {const family = $derived(acceptedFamily(element))}
    {const summary = $derived(placeSummary(element))}
    {const { evidence, note } = $derived(element.details)}
    {const assigned = $derived(assignedVehicleLabel(element))}
    <li
      animate:flip={{ duration: FLIP_MS }}
      data-place={element.id}
      class="flex items-center gap-2 border-b border-border bg-background py-3 sm:gap-4"
    >
      <span
        {@attach fromAction(dragHandle)}
        aria-hidden="true"
        tabindex="-1"
        class="flex min-h-11 shrink-0 touch-none items-center gap-1 text-muted-foreground"
      >
        <GripVertical size={18} />
        <span class="w-5 text-right font-mono tabular-nums">{index + 1}</span>
      </span>
      <VehicleShape
        prototype={element.prototype}
        planned={!element.assigned_vehicle}
        class={[
          'hidden w-20 @md:block',
          element.assigned_vehicle
            ? 'text-[color:var(--primary-text,var(--primary))]'
            : 'text-muted-foreground'
        ].join(' ')}
      />
      <div class="min-w-0 flex-1 text-sm wrap-anywhere">
        <p class="flex flex-wrap items-center gap-x-2 text-base font-medium text-foreground">
          {series}
          {#if isTractionSlot(element)}
            <span
              class="inline-flex items-center gap-1 text-xs font-medium text-[color:var(--primary-text,var(--primary))]"
            >
              <Zap size={12} aria-hidden="true" />
              {m.formations_traction()}
            </span>
          {/if}
        </p>
        <p class="line-clamp-1 text-muted-foreground">
          {prototypeDetails(element.prototype)} · {element.prototype.railwayCompanyName}
        </p>
        {#if family}
          <p class="text-foreground">{m.formations_any_of_family({ family })}</p>
        {/if}
        {#if summary}<p class="text-foreground">{summary}</p>{/if}
        {#if evidence}
          <p class="text-foreground">
            {evidence === 'ASSUMED'
              ? m.formations_evidence_assumed()
              : m.formations_evidence_documented()}
          </p>
        {/if}
        {#if note}<p class="whitespace-pre-line text-muted-foreground">{note}</p>{/if}
        {#if element.assigned_vehicle}
          <div class="flex flex-wrap items-center gap-x-1">
            <a
              href={resolve(
                `collection/${element.assigned_vehicle.collection_item_id.split(':').pop() ?? ''}`
              )}
              aria-label={`${m.maintenance_open_model()}: ${assigned}`}
              class="inline-flex min-h-11 items-center rounded-sm font-medium text-[color:var(--primary-text,var(--primary))] outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring md:min-h-0"
            >
              {assigned}
            </a>
            <MatchMark {element} />
          </div>
          <PeriodWarning text={epochWarning(element.assigned_vehicle.epoch, period)} />
        {:else if element.stock_not_found}
          <p class="font-medium text-foreground">{m.formations_stock_not_found()}</p>
        {/if}
        {#if element.assigned_model}
          <p class="text-muted-foreground">
            {element.assigned_model.manufacturer}
            <span class="font-mono">{element.assigned_model.product_code}</span>
          </p>
        {/if}
        <WagonLoads {element} />
      </div>
      {#if !element.assigned_vehicle}
        <Button
          variant="outline"
          class="h-11 shrink-0 px-3 md:h-9"
          aria-label={`${m.formations_assign_model()}: ${series}`}
          onclick={() => onAssign(element)}
        >
          <Link2 size={18} aria-hidden="true" />
          <span class="hidden @lg:inline">{m.formations_assign_model()}</span>
        </Button>
      {/if}
      <ActionMenu
        label={`${m.maintenance_more_actions()}: ${index + 1}, ${series}`}
        actions={actionsFor(element, index)}
      />
    </li>
  {/each}
</ol>
