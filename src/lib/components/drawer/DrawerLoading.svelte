<script lang="ts">
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import * as m from '#lib/paraglide/messages.js';
</script>

<div class="flex flex-col items-center justify-center gap-4 py-20">
  <Loader2 size={32} class="animate-spin text-primary" />
  <p class="text-sm font-bold tracking-widest text-muted-foreground uppercase">
    {m.track_purchase_loading()}
  </p>
</div>
