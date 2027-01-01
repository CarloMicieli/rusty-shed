<script lang="ts">
  import { tick } from 'svelte';
  import type { RailwayModel } from '#lib/types/railway-model.ts';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import type { Language } from '#lib/bindings.ts';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import ManufacturerLogo from '#lib/components/ManufacturerLogo.svelte';
  import LanguageFallbackBadge from '#lib/components/LanguageFallbackBadge.svelte';
  import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { MAX_DESCRIPTION_LENGTH, type ReferenceText } from '#lib/utils/localized-text.ts';
  import TextReference from '#lib/components/TextReference.svelte';
  import { modelTitle } from '#lib/utils/rolling-stock-summary.ts';

  interface _Props {
    model: RailwayModel;
    editable?: boolean;
    /** Shown while editing */
    reference?: ReferenceText | null;
    onEditStart?: () => void;
    /** Rejects when nothing was saved, after telling the user */
    onDescriptionSave?: (value: string) => Promise<void>;
  }

  const {
    model,
    editable = false,
    reference = null,
    onEditStart,
    onDescriptionSave
  }: _Props = $props();

  const hasDescription = $derived(!!model.description?.trim());
  /** The logo above the title already names the manufacturer */
  const title = $derived(
    !hasDescription && manufacturerLogos.find(model.manufacturer_id)
      ? model.product_code
      : modelTitle(model)
  );
  const isSet = $derived(model.rolling_stock.length > 1);

  const currentLocale = getLocale() as Language;
  /** Empty when the text shown is of another language, which is not a draft for this one */
  const ownDescription = $derived(
    model.descriptionLang === currentLocale ? (model.description ?? '') : ''
  );

  let isEditingDescription = $state(false);
  let descriptionDraft = $state('');
  let isSavingDescription = $state(false);
  let descriptionInput = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (!isEditingDescription) {
      descriptionDraft = ownDescription;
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
    onEditStart?.();
  }

  function cancelDescriptionEditing() {
    isEditingDescription = false;
    descriptionDraft = ownDescription;
  }

  async function saveDescription() {
    // Leaving the field while it is saved would save it twice
    if (isSavingDescription) return;
    const value = descriptionDraft.trim();
    if (!onDescriptionSave || value === '' || value === ownDescription.trim()) {
      isEditingDescription = false;
      return;
    }

    const hadFocus = document.activeElement === descriptionInput;
    isSavingDescription = true;
    try {
      await onDescriptionSave(value);
      isEditingDescription = false;
    } catch {
      // Whoever saves it says why; what was written stays, to save it again
      if (hadFocus) void tick().then(() => descriptionInput?.focus());
    } finally {
      isSavingDescription = false;
    }
  }
</script>

<div class="min-w-0">
  <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-muted-foreground">
    <!-- Without a description, the title says what the logo does not -->
    <ManufacturerLogo manufacturerId={model.manufacturer_id} label={model.manufacturer} class="h-8">
      {#if hasDescription}<span>{model.manufacturer}</span>{/if}
    </ManufacturerLogo>
    {#if hasDescription}
      <span class="font-mono">{model.product_code}</span>
    {/if}
    {#if isSet}
      <Badge variant="outline">{m.railway_model_set_badge()}</Badge>
    {/if}
    {#if hasDescription}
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
      maxlength={MAX_DESCRIPTION_LENGTH}
      disabled={isSavingDescription}
    />
    {#if reference}
      <div class="mt-2"><TextReference {reference} /></div>
    {/if}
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
          {title}
        </button>
      {:else}
        <span class="line-clamp-2">{title}</span>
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
