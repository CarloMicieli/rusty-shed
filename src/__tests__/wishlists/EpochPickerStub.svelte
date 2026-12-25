<script lang="ts">
  // The real picker needs the Tooltip.Provider of the layout
  let {
    value = $bindable(),
    error
  }: {
    value?: string | null;
    error?: string;
  } = $props();
</script>

<button type="button" onclick={() => (value = 'IV')}>IV</button>
{#if error}<p>{error}</p>{/if}
