<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';

  interface Props {
    /** Nothing is shown without one */
    text: string | null;
  }

  const { text }: Props = $props();
</script>

{#if text}
  <span class="flex items-start gap-1 text-sm font-medium text-foreground">
    <TriangleAlert size={14} class="mt-1 shrink-0" aria-hidden="true" />
    {text}
  </span>
{/if}
