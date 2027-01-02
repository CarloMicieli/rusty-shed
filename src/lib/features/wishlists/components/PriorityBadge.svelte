<script lang="ts">
  import type { WishlistPriority } from '#lib/bindings.ts';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { PRIORITY_LEVELS } from '../utils/priority';

  interface Props {
    priority: WishlistPriority;
  }

  const { priority }: Props = $props();

  const level = $derived(PRIORITY_LEVELS.find((entry) => entry.priority === priority));
</script>

{#if level}
  <Badge variant="outline">
    <span class={['size-2 shrink-0 rounded-full', level.color]} aria-hidden="true"></span>
    {level.longLabel()}
  </Badge>
{/if}
