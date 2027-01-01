<script lang="ts">
  /** Whether a model was bought, or only ordered */
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    isPreorder: boolean;
    disabled?: boolean;
    onChange: (isPreorder: boolean) => void;
  }

  const { isPreorder, disabled = false, onChange }: Props = $props();
  const id = $props.id();

  const choices = $derived([
    { value: false, label: m.add_model_purchase_type_standard() },
    { value: true, label: m.add_model_purchase_type_preorder() }
  ]);
</script>

<div role="group" aria-labelledby="{id}-label">
  <p id="{id}-label" class="text-[10px] font-bold text-muted-foreground uppercase">
    {m.add_model_purchase_type()}
  </p>
  <div class="flex gap-1 rounded-lg border border-border/60 p-0.5">
    {#each choices as { value, label } (value)}
      <button
        type="button"
        aria-pressed={isPreorder === value}
        class={[
          'min-h-11 flex-1 rounded px-2 py-1 text-xs transition-colors sm:min-h-8',
          isPreorder === value
            ? 'bg-primary/15 font-medium text-foreground'
            : 'text-muted-foreground hover:text-foreground'
        ]}
        {disabled}
        onclick={() => onChange(value)}
      >
        {label}
      </button>
    {/each}
  </div>
</div>
