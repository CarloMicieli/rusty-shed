<script lang="ts">
  import type { Snippet } from 'svelte';
  import Box from '@lucide/svelte/icons/box';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    /** Says why there is nothing to see */
    text?: string;
    /** Shows a smaller icon, without the text */
    compact?: boolean;
    /** Actions, such as a button to add an image */
    children?: Snippet;
  }

  const { text = m.railway_model_no_image(), compact = false, children }: Props = $props();
</script>

<div class="flex h-full w-full items-center justify-center">
  <div class="flex flex-col items-center gap-3 px-2 text-center text-muted-foreground">
    <Box class={compact ? 'size-6' : 'size-8'} aria-hidden="true" />
    {#if !compact}
      <p class="text-sm">{text}</p>
    {/if}
    {@render children?.()}
  </div>
</div>
