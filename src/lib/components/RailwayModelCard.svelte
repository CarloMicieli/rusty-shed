<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { RailwayModel } from '$lib/types/railway-model';
  import * as m from '$lib/paraglide/messages';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import { commands, type Language, type RailwayModelTranslations } from '$lib/bindings';
  import Languages from '@lucide/svelte/icons/languages';
  import { Button } from '$lib/components/ui/button';
  import ModelTextsDrawer from '$lib/components/model-details/ModelTextsDrawer.svelte';
  import { LANGUAGES, type ReferenceText } from '$lib/utils/localized-text';
  import ImageEditor from '$lib/components/image/ImageEditor.svelte';
  import RailwayModelCardHeader from '$lib/components/model-details/RailwayModelCardHeader.svelte';
  import RollingStockSection from '$lib/components/model-details/RollingStockSection.svelte';
  import ModelSpecTiles from '$lib/components/model-details/components/ModelSpecTiles.svelte';
  import { useRollingStockEditor } from '$lib/components/model-details/useRollingStockEditor.svelte';
  import ModelDetails from '$lib/components/model-details/components/ModelDetails.svelte';

  interface RailwayModelCardProps {
    /** The railway model to display */
    model: RailwayModel;

    /** Whether to enable editing features (image upload) */
    editable?: boolean;

    /** Optional class for styling customization */
    class?: string;

    /** Callback when image is uploaded (if editable=true) */
    onImageUploaded?: (imagePath: string) => void;

    /** Callback when errors occur */
    onError?: (error: string) => void;

    /** Callback after a successful model update */
    onModelUpdated?: () => Promise<void> | void;

    /** When true, hides collection-only fields like Coupler Type. */
    isWishlist?: boolean;
    /** Shown between what identifies the model and its rolling stock */
    beforeDetails?: Snippet;
  }

  let {
    model,
    editable = false,
    class: className = '',
    onImageUploaded,
    onError,
    onModelUpdated,
    isWishlist = false,
    beforeDetails
  }: RailwayModelCardProps = $props();

  const editor = useRollingStockEditor(
    () => model,
    () => onModelUpdated?.()
  );

  $effect(() => {
    if (editable) void editor.loadSpecs(model.rolling_stock.map((unit) => unit.id));
  });

  // ─────────────────────────────────────────────────────────────────────────
  // Image handling
  // ─────────────────────────────────────────────────────────────────────────

  async function uploadImage(fileName: string, fileData: number[]) {
    await commands.uploadModelImageBytes({ modelId: model.id, fileName, fileData });
  }

  async function deleteImage() {
    await commands.deleteModelImage({ modelId: model.id });
  }

  async function handleImageChanged(change: 'saved' | 'deleted') {
    if (change === 'saved') {
      onImageUploaded?.(`models/${model.manufacturer}_${model.product_code}`);
    }
    await onModelUpdated?.();
  }

  // ─────────────────────────────────────────────────────────────────────────
  // Texts
  // ─────────────────────────────────────────────────────────────────────────

  const locale = getLocale() as Language;

  let isTextsDrawerOpen = $state(false);
  let texts = $state.raw<RailwayModelTranslations | null>(null);

  /** Only needed to show the English text next to the one being written */
  async function loadTexts() {
    if (locale === 'en') return;
    const { id } = model;
    try {
      const loaded = await commands.getRailwayModelTranslations(id);
      if (id === model.id) texts = loaded;
    } catch (err) {
      console.error('Failed to load the model texts:', err);
    }
  }

  function referenceFor(field: 'description' | 'details'): ReferenceText | null {
    const english = texts?.railwayModelId === model.id ? texts[field].en : null;
    if (locale !== 'en' && english) return { lang: 'en', text: english };
    const [text, lang] =
      field === 'description'
        ? [model.description, model.descriptionLang]
        : [model.details, model.detailsLang];
    return text && lang && lang !== locale ? { lang, text } : null;
  }

  async function saveDescription(value: string) {
    try {
      await commands.updateRailwayModelText({
        railwayModelId: model.id,
        field: 'Description',
        value,
        lang: locale
      });
    } catch {
      onError?.(m.edit_save_error());
      throw new Error('Failed to save description');
    }
    await onModelUpdated?.();
  }

  async function saveDetails(value: string) {
    try {
      await commands.updateRailwayModelText({
        railwayModelId: model.id,
        field: 'Details',
        value,
        lang: locale
      });
    } catch {
      onError?.(m.details_save_failed());
      throw new Error('Failed to save details');
    }
    await onModelUpdated?.();
  }
</script>

<div class="railway-model-card @container space-y-4 {className}">
  <section class="rounded-lg border border-border bg-card p-4">
    <div class="flex flex-col gap-4 @lg:flex-row @lg:items-start">
      <div class="w-full max-w-72 shrink-0 @lg:w-56 @3xl:w-64">
        <ImageEditor
          id={model.id}
          imagePath={model.image_path ?? null}
          alt="{model.manufacturer} {model.product_code}"
          label={m.railway_model_image_alt()}
          {editable}
          compact
          onSave={uploadImage}
          onDelete={deleteImage}
          onChanged={handleImageChanged}
          {onError}
        />
      </div>

      <div class="min-w-0 flex-1 space-y-3">
        <RailwayModelCardHeader
          {model}
          {editable}
          reference={referenceFor('description')}
          onEditStart={loadTexts}
          onDescriptionSave={editable ? saveDescription : undefined}
        />

        <ModelSpecTiles {model} {editable} {editor} {onModelUpdated} />
      </div>
    </div>
  </section>

  {@render beforeDetails?.()}

  <RollingStockSection {model} {editor} {editable} {onModelUpdated} {isWishlist} />

  <section class="rounded-lg border border-border bg-card p-4" data-testid="notes">
    <div class="mb-2 flex items-center justify-between gap-3">
      <h2 class="text-base font-semibold text-foreground">{m.railway_model_notes()}</h2>
      {#if editable}
        <Button
          variant="ghost"
          size="sm"
          class="text-muted-foreground"
          onclick={() => (isTextsDrawerOpen = true)}
        >
          <Languages aria-hidden="true" />
          {m.model_texts_all_languages({ count: LANGUAGES.length })}
        </Button>
      {/if}
    </div>
    {#if editable || model.details}
      <ModelDetails
        details={model.details ?? ''}
        detailsLang={model.detailsLang}
        currentLocale={locale}
        {editable}
        reference={referenceFor('details')}
        onEditStart={loadTexts}
        onSave={saveDetails}
      />
    {/if}
  </section>
</div>

{#if isTextsDrawerOpen}
  <ModelTextsDrawer
    railwayModelId={model.id}
    onSaved={() => onModelUpdated?.()}
    onClose={() => (isTextsDrawerOpen = false)}
  />
{/if}
