<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { ExtraBudgetDto } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { monthNames } from '../utils/budget-year';

  interface Props {
    extras: ExtraBudgetDto[];
    onAdd: () => void;
    onRemove: (extra: ExtraBudgetDto) => void;
  }

  const { extras, onAdd, onRemove }: Props = $props();

  const names = $derived(monthNames(regionalManager.locale));
</script>

<section aria-labelledby="budget-extras">
  <div class="mb-2 flex items-center justify-between gap-4">
    <h2 id="budget-extras" class="text-xl font-semibold">{m.budget_extra_budget()}</h2>
    <Button
      variant="outline"
      class="h-11 md:h-9"
      aria-label={m.budget_extra_add_button()}
      onclick={onAdd}
    >
      <Plus size={18} aria-hidden="true" />
      {m.budget_extra_save_button()}
    </Button>
  </div>

  {#if extras.length === 0}
    <p class="max-w-prose text-muted-foreground">{m.budget_extras_empty()}</p>
  {:else}
    <ul class="divide-y divide-border border-y border-border">
      {#each extras as extra (extra.id)}
        {const amount = $derived(regionalManager.formatCurrencyWith(extra.amount, extra.currency))}
        <li class="flex items-center gap-4 py-2 text-sm">
          <div class="min-w-0 flex-1">
            <p class="text-base font-medium text-foreground">{names[extra.month - 1]}</p>
            {#if extra.reason}
              <p class="wrap-anywhere text-muted-foreground">{extra.reason}</p>
            {/if}
          </div>
          <p class="font-medium whitespace-nowrap text-foreground tabular-nums">{amount}</p>
          <Button
            variant="ghost"
            size="icon"
            class="size-11 shrink-0 md:size-9"
            aria-label={`${m.budget_extra_remove()}: ${names[extra.month - 1]}, ${amount}`}
            title={m.budget_extra_remove()}
            onclick={() => onRemove(extra)}
          >
            <Trash2 size={16} aria-hidden="true" />
          </Button>
        </li>
      {/each}
    </ul>
  {/if}
</section>
