<script lang="ts">
  import type { Component } from 'svelte';
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';

  // The layout provides this to every page
  const { component: Page }: { component: Component } = $props();
</script>

<Tooltip.Provider><Page /></Tooltip.Provider>
