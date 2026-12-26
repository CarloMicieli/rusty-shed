<script lang="ts">
  import type { DuplicateDetails } from '#lib/bindings.ts';
  import DisclosureSection from '#lib/components/DisclosureSection.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { recordLabel } from '../utils/record-counts';

  interface Props {
    details: DuplicateDetails;
  }

  const { details }: Props = $props();

  const groups = $derived(
    (Object.keys(details) as (keyof DuplicateDetails)[])
      .map((key) => ({ key, label: recordLabel(key), names: details[key] }))
      .filter(({ names }) => names.length > 0)
  );
  const count = $derived(groups.reduce((sum, { names }) => sum + names.length, 0));
</script>

{#if count > 0}
  <DisclosureSection
    title={m.import_duplicates_show()}
    summary={String(count)}
    class="rounded-lg border border-border px-4"
  >
    <div class="space-y-4">
      {#each groups as group (group.key)}
        <section>
          <h4 class="mb-2 text-sm font-medium text-muted-foreground">{group.label}</h4>
          <ul class="flex flex-wrap gap-2">
            {#each group.names as name, index (index)}
              <li class="max-w-full rounded-md bg-muted px-2 py-1 text-xs break-all">{name}</li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>
  </DisclosureSection>
{/if}
