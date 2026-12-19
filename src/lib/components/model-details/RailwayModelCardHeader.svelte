<script lang="ts">
  import { tick } from 'svelte';
  import type { RailwayModel } from '$lib/types/railway-model';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import type { Language } from '$lib/bindings';
  import LanguageFallbackBadge from '$lib/components/LanguageFallbackBadge.svelte';
  import * as m from '$lib/paraglide/messages';

  interface _Props {
    model: RailwayModel;
    editable?: boolean;
    onDescriptionSave?: (value: string) => Promise<void>;
  }

  const { model, editable = false, onDescriptionSave }: _Props = $props();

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
  {#if editable && isEditingDescription}
    <input
      bind:this={descriptionInput}
      aria-label={m.railway_model_field_description()}
      class="w-full rounded-sm border border-border bg-card px-2 py-1 text-xl font-semibold text-foreground outline-none focus:border-primary"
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
  {:else if editable}
    <h1
      class="font-sans text-xl leading-snug font-semibold tracking-normal text-foreground normal-case sm:text-2xl"
    >
      <button
        type="button"
        class="cursor-text rounded-sm text-left outline-none hover:bg-primary/10 focus-visible:ring-2 focus-visible:ring-ring"
        onclick={startDescriptionEditing}
      >
        {model.description || m.details_placeholder()}
      </button>
    </h1>
  {:else if model.description}
    <h1
      class="font-sans text-xl leading-snug font-semibold tracking-normal text-foreground normal-case sm:text-2xl"
    >
      {model.description}
    </h1>
  {/if}

  <p class="mt-1 flex flex-wrap items-center gap-x-2 text-sm text-muted-foreground">
    <span>{model.manufacturer}</span>
    <span class="font-mono">{model.product_code}</span>
    {#if model.description && model.descriptionLang !== currentLocale}
      <LanguageFallbackBadge lang={model.descriptionLang} />
    {/if}
  </p>
</div>
