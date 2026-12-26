<script lang="ts">
  import { cn } from '#lib/utils.ts';

  let { class: className }: { class?: string } = $props();
</script>

<div
  class={cn('animate-pulse rounded-md bg-muted', className)}
  data-slot="skeleton"
  aria-hidden="true"
></div>
