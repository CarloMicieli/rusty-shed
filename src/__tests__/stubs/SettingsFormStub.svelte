<script lang="ts">
  import type { UpdateSettingsPayload } from '#lib/services/index.ts';

  interface Props {
    onsubmit: (payload: UpdateSettingsPayload) => void;
    onconvert?: () => void;
  }

  const { onsubmit, onconvert }: Props = $props();
</script>

<button type="button" onclick={() => onsubmit({ currency: 'USD', language: 'de' })}>
  submit-settings
</button>
<button type="button" onclick={onconvert}>convert-purchases</button>
