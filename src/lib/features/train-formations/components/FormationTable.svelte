<script lang="ts">
  import { resolve } from '$app/paths';
  import Copy from '@lucide/svelte/icons/copy';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { TrainFormationSummary } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { categoryName } from '../utils/category-name';
  import { routeLabel, yearRange } from '../utils/formation-vehicles';

  interface Props {
    formations: TrainFormationSummary[];
    onEdit: (formation: TrainFormationSummary) => void;
    onDuplicate: (formation: TrainFormationSummary) => void;
    onDelete: (formation: TrainFormationSummary) => void;
  }

  const { formations, onEdit, onDuplicate, onDelete }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-3 align-middle';
</script>

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm">
    <thead>
      <tr>
        <th scope="col" class={headClass}>{m.formations_form_name_label()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">
          {m.formations_form_category_label()}
        </th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">
          {m.formations_form_epoch_label()}
        </th>
        <th scope="col" class="{headClass} w-24 @2xl:w-32">{m.formations_owned_and_total()}</th>
        <th scope="col" class="{headClass} w-16">
          <span class="sr-only">{m.maintenance_more_actions()}</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {#each formations as formation (formation.id)}
        {const category = $derived(formation.category && categoryName(formation.category))}
        {const period = $derived(
          [formation.epoch, yearRange(formation)].filter(Boolean).join(' · ')
        )}
        {const route = $derived(routeLabel(formation.route))}
        {const details = $derived([category, period].filter(Boolean).join(' · '))}
        <tr class="hover:bg-muted/50">
          <!-- Long words may break, or they would push the table past a phone screen -->
          <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
            <a
              href={resolve(`train-formations/${encodeURIComponent(formation.id)}`)}
              class="line-clamp-2 rounded-sm text-base font-medium text-foreground outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
            >
              {formation.name}
            </a>
            {#if route}<span class="line-clamp-1 text-muted-foreground">{route}</span>{/if}
            {#if details}
              <span class="line-clamp-1 text-muted-foreground @2xl:hidden">{details}</span>
            {/if}
            {#if formation.element_count > 0 && !formation.has_traction}
              <span
                class="block text-xs font-medium text-[color:var(--primary-text,var(--primary))]"
              >
                {m.formations_no_traction()}
              </span>
            {/if}
          </th>
          <td class="{cellClass} hidden @2xl:table-cell">{category ?? '—'}</td>
          <td class="{cellClass} hidden @2xl:table-cell">{period || '—'}</td>
          <td class="{cellClass} font-mono text-lg font-semibold tabular-nums">
            {formation.owned_count}<span class="font-normal text-muted-foreground">
              /{formation.element_count}
            </span>
          </td>
          <td class="{cellClass} text-right">
            <ActionMenu
              label={`${m.maintenance_more_actions()}: ${formation.name}`}
              actions={[
                {
                  label: m.formations_edit_formation(),
                  icon: Pencil,
                  onSelect: () => onEdit(formation)
                },
                {
                  label: m.formations_duplicate_formation(),
                  icon: Copy,
                  onSelect: () => onDuplicate(formation)
                },
                {
                  label: m.formations_delete_formation(),
                  icon: Trash2,
                  destructive: true,
                  onSelect: () => onDelete(formation)
                }
              ]}
            />
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
