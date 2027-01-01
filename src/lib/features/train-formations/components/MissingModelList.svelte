<script lang="ts">
  import { resolve } from '$app/paths';
  import type { MissingModelView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { prototypeName } from '#lib/utils/prototypes.ts';
  import { kindLabel, vehicleKind } from '../utils/formation-vehicles';
  import { acceptedFamily } from '../utils/vehicle-match';
  import RollingStockSymbol from '#lib/components/rolling-stock-symbol/RollingStockSymbol.svelte';

  interface Props {
    missing: MissingModelView[];
  }

  const { missing }: Props = $props();

  const rows = $derived(
    missing.flatMap(({ prototypes, match_rule, count, formations }) => {
      const [first] = prototypes;
      if (!first) return [];
      const family = acceptedFamily({ prototype: first, match_rule });
      const names = prototypes.map(prototypeName).join(', ');
      return {
        id: `${match_rule} ${first.id}`,
        prototype: first,
        title: family ? m.formations_any_of_family({ family }) : names,
        details: [
          family && names,
          !family && first.friendlyName,
          kindLabel(vehicleKind(first)),
          first.railwayCompanyName
        ]
          .filter(Boolean)
          .join(' · '),
        count,
        formations
      };
    })
  );
</script>

<ul class="divide-y divide-border border-y border-border">
  {#each rows as { id, prototype, title, details, count, formations } (id)}
    <li class="flex items-center gap-4 py-3">
      <RollingStockSymbol
        vehicle={prototype}
        planned
        class="hidden w-28 text-muted-foreground sm:block"
      />
      <div class="min-w-0 flex-1 wrap-anywhere">
        <p class="font-medium">{title}</p>
        <p class="text-sm text-muted-foreground">{details}</p>
        <ul class="mt-1 flex flex-wrap gap-x-4 text-sm">
          {#each formations as formation (formation.formation_id)}
            <li>
              <a
                href={resolve(`train-formations/${encodeURIComponent(formation.formation_id)}`)}
                class="rounded-sm underline underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-ring"
              >
                {formation.formation_name}
              </a>
              {#if formation.count > 1}
                <span class="text-muted-foreground">× {formation.count}</span>
              {/if}
            </li>
          {/each}
        </ul>
      </div>
      <p class="shrink-0 font-mono text-lg font-semibold">
        <span class="sr-only">{m.formations_missing_places()}:</span>
        {count}
      </p>
    </li>
  {/each}
</ul>
