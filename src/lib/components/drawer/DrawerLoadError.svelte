<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';

  interface Props {
    /** What could not be loaded; the form, when missing */
    message?: string;
    onRetry: () => void;
  }

  let { message = m.scenery_error_load_form(), onRetry }: Props = $props();
</script>

<!-- Takes the place of a form that can't be filled in without the data that is missing -->
<div class="space-y-4 p-4 text-center" role="alert">
  <p class="text-destructive">{message}</p>
  <Button variant="outline" onclick={onRetry}>{m.maintenance_error_retry()}</Button>
</div>
