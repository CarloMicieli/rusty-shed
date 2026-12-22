<script lang="ts">
  import { tick } from 'svelte';
  import type { RailwayModel } from '$lib/types/railway-model';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import type { Language } from '$lib/bindings';
  import { Badge } from '$lib/components/ui/badge';
  import { Button } from '$lib/components/ui/button';
  import LanguageFallbackBadge from '$lib/components/LanguageFallbackBadge.svelte';
  import * as m from '$lib/paraglide/messages';
  import { modelTitle } from './components/rolling-stock-summary';

  interface _Props {
    model: RailwayModel;
    editable?: boolean;
    onDescriptionSave?: (value: string) => Promise<void>;
  }

  const { model, editable = false, onDescriptionSave }: _Props = $props();

  const hasDescription = $derived(!!model.description?.trim());
  const isSet = $derived(model.rolling_stock.length > 1);

  const currentLocale = getLocale() as Language;

  let isEditingDescription = $state(false);
  let descriptionDraft = $state('');
  let isSavingDescription = $state(false);
  let descriptionInput = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (!isEditingDescription) {
      descriptionDraft = model.description ?? '';
    }
  });

  $effect(() => {
    if (isEditingDescription) {
      void tick().then(() => descriptionInput?.focus());
    }
  });

  function startDescriptionEditing() {
    if (!editable) return;
    isEditingDescription = true;
  }

  function cancelDescriptionEditing() {
    isEditingDescription = false;
    descriptionDraft = model.description ?? '';
  }

  async function saveDescription() {
    if (!onDescriptionSave || descriptionDraft === model.description) {
      isEditingDescription = false;
      return;
    }

    try {
      isSavingDescription = true;
      await onDescriptionSave(descriptionDraft);
    } finally {
      isSavingDescription = false;
      isEditingDescription = false;
    }
  }
</script>

<div class="min-w-0">
  <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-muted-foreground">
    <!-- Without a description, the title already says this -->
    {#if hasDescription}
      <span>{model.manufacturer}</span>
      <span class="font-mono">{model.product_code}</span>
    {/if}
    {#if isSet}
      <Badge variant="outline">{m.railway_model_set_badge()}</Badge>
    {/if}
    {#if hasDescription && model.descriptionLang !== currentLocale}
      <LanguageFallbackBadge lang={model.descriptionLang} />
    {/if}
  </div>

  {#if editable && isEditingDescription}
    <input
      bind:this={descriptionInput}
      aria-label={m.railway_model_field_description()}
      class="mt-1 w-full rounded-sm border border-border bg-card px-2 py-1 text-xl font-semibold text-foreground outline-none focus:border-primary"
      bind:value={descriptionDraft}
      onblur={saveDescription}
      onkeydown={(e) => {
        if (e.key === 'Enter') {
          e.preventDefault();
          void saveDescription();
        }
        if (e.key === 'Escape') {
          e.preventDefault();
          cancelDescriptionEditing();
        }
      }}
      disabled={isSavingDescription}
    />
  {:else}
    <h1
      class="mt-1 font-sans! text-xl leading-snug font-semibold tracking-normal! text-foreground! normal-case! text-shadow-none!"
      title={modelTitle(model)}
    >
      {#if editable && hasDescription}
        <button
          type="button"
          class="line-clamp-2 cursor-text rounded-sm text-left outline-none hover:bg-primary/10 focus-visible:ring-2 focus-visible:ring-ring"
          onclick={startDescriptionEditing}
        >
          {modelTitle(model)}
        </button>
      {:else}
        <span class="line-clamp-2">{modelTitle(model)}</span>
      {/if}
    </h1>
    {#if editable && !hasDescription}
      <Button
        variant="ghost"
        size="sm"
        class="-ml-3 text-muted-foreground"
        onclick={startDescriptionEditing}
      >
        {m.railway_model_add_description()}
      </Button>
    {/if}
  {/if}
</div>
