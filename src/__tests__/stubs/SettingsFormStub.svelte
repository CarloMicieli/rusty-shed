<script lang="ts">
  import type { UpdateSettingsInput_Deserialize } from '#lib/bindings.ts';

  interface Props {
    onsubmit: (payload: UpdateSettingsInput_Deserialize) => void;
    onconvert?: () => void;
  }

  const { onsubmit, onconvert }: Props = $props();
</script>

<button type="button" onclick={() => onsubmit({ currency: 'USD', language: 'de' })}>
  submit-settings
</button>
<button type="button" onclick={onconvert}>convert-purchases</button>
