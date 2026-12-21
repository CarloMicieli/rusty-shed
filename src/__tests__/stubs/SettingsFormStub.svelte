<script lang="ts">
  import type { UpdateSettingsPayload } from '$lib/services';

  const { onsubmit }: { onsubmit: (payload: UpdateSettingsPayload) => void } = $props();
</script>

<button type="button" onclick={() => onsubmit({ currency: 'USD', language: 'de' })}>
  submit-settings
</button>
