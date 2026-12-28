<script lang="ts">
  import { resolve } from '$app/paths';
  import type { FormationUsageView } from '#lib/bindings.ts';

  interface Props {
    formations: FormationUsageView[];
  }

  const { formations }: Props = $props();
</script>

<!-- The gap separates the links on screen, the list for screen readers -->
<ul class="inline-flex flex-wrap gap-x-3 gap-y-1">
  {#each formations as { formation_id, formation_name } (formation_id)}
    <li>
      <a
        href={resolve(`train-formations/${encodeURIComponent(formation_id)}`)}
        class="rounded-sm text-foreground underline underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-ring"
      >
        {formation_name}
      </a>
    </li>
  {/each}
</ul>
