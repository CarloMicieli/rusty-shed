<script lang="ts">
  import { resolve } from '$app/paths';
  import PackageIcon from '@lucide/svelte/icons/package';
  import Wrench from '@lucide/svelte/icons/wrench';
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import type { AttentionItem } from '../utils/home-items';

  interface Props {
    items: AttentionItem[];
    onLogService: (ownedRollingStockId: string) => void;
  }

  const { items, onLogService }: Props = $props();

  function reason(item: AttentionItem): string {
    const date = item.date ? regionalManager.formatDate(item.date) : null;
    if (item.kind === 'service') {
      return date ? m.home_service_due({ date }) : m.home_service_unscheduled();
    }

    const expected = item.isLate
      ? m.home_preorder_late({ date: date ?? '' })
      : m.home_preorder_expected({ date: date ?? '' });
    if (!item.balance) return expected;
    const amount = regionalManager.formatCurrencyWith(item.balance.amount, item.balance.currency);
    return `${expected} · ${m.home_preorder_balance({ amount })}`;
  }
</script>

<ul class="divide-y divide-border rounded-lg border border-border bg-card px-4">
  {#each items as item (item.id)}
    {const Icon = $derived(item.kind === 'service' ? Wrench : PackageIcon)}
    <!-- The button goes below the text when they do not fit side by side -->
    <li class="flex flex-wrap items-center justify-end gap-x-4 gap-y-2 py-3">
      <div class="flex min-w-0 flex-1 basis-44 items-center gap-3">
        <Icon
          size={20}
          class="shrink-0 text-[color:var(--primary-text,var(--primary))]"
          aria-hidden="true"
        />
        <div class="min-w-0 flex-1">
          <p class="line-clamp-2 font-medium text-foreground">{item.title}</p>
          <p class="text-sm text-muted-foreground">{reason(item)}</p>
        </div>
      </div>
      {#if item.kind === 'service'}
        <Button
          variant="outline"
          aria-label={`${m.collection_panel_log_service()}: ${item.title}`}
          onclick={() => onLogService(item.ownedRollingStockId)}
        >
          {m.home_log_service()}
        </Button>
      {:else}
        <Button
          variant="outline"
          href={resolve(`collection/${item.collectionItemId.split(':').pop()}`)}
          aria-label={`${m.collection_panel_open()}: ${item.title}`}
        >
          {m.home_open()}
        </Button>
      {/if}
    </li>
  {/each}
</ul>
