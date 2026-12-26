<script lang="ts">
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import EpochPicker from '#lib/components/drawer/EpochPicker.svelte';

  let { value, onchange }: { value: string | null; onchange: (value: string | null) => void } =
    $props();
</script>

<Tooltip.Provider>
  <EpochPicker label="Epoch" {value} {onchange} />
</Tooltip.Provider>
