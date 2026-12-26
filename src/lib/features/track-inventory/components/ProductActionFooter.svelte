<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { Button } from '#lib/components/index.ts';

  interface Props {
    onCancel: () => void;
    onSubmit: (e: Event) => void;
    submitting?: boolean;
  }

  let { onCancel, onSubmit, submitting = false }: Props = $props();
</script>

<div class="flex justify-end gap-3 pt-4">
  <Button
    type="button"
    onclick={onCancel}
    class="px-8 text-muted-foreground hover:bg-transparent hover:text-foreground"
    variant="ghost"
    disabled={submitting}
  >
    {m.track_product_cancel()}
  </Button>
  <Button
    type="submit"
    variant="rusty"
    class="h-12 min-w-[180px] px-8"
    disabled={submitting}
    onclick={onSubmit}
  >
    {#if submitting}
      <Loader2 size={18} class="mr-2 animate-spin" />
      <span>{m.track_product_creating()}</span>
    {:else}
      {m.track_product_submit()}
    {/if}
  </Button>
</div>
