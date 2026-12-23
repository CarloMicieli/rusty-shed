<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { RailwayModel } from '$lib/types/railway-model';
  import BadgePicker from '$lib/components/BadgePicker.svelte';
  import InPlaceEdit from '$lib/components/InPlaceEdit.svelte';
  import * as m from '$lib/paraglide/messages';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import {
    commands,
    type Scale,
    type Category,
    type Language,
    type RailwayModelTranslations
  } from '$lib/bindings';
  import Languages from '@lucide/svelte/icons/languages';
  import { Button } from '$lib/components/ui/button';
  import ModelTextsDrawer from '$lib/components/model-details/ModelTextsDrawer.svelte';
  import { LANGUAGES, type ReferenceText } from '$lib/utils/localized-text';
  import ImageEditor from '$lib/components/image/ImageEditor.svelte';
  import RailwayModelCardHeader from '$lib/components/model-details/RailwayModelCardHeader.svelte';
  import RollingStockSection from '$lib/components/model-details/RollingStockSection.svelte';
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

    /** Set to false where the page already shows the status elsewhere */
    showStatus?: boolean;
  }

  let {
    model,
    editable = false,
    class: className = '',
    onImageUploaded,
    onError,
    onModelUpdated,
    isWishlist = false,
    beforeDetails,
    showStatus = true
  }: RailwayModelCardProps = $props();

  // ─────────────────────────────────────────────────────────────────────────
  // State
  // ─────────────────────────────────────────────────────────────────────────

  interface ModelOverrides {
    scale?: string;
    era?: string;
    category?: string;
    deliveryDate?: string;
  }

  interface ModelSnapshot {
    scale: string;
    era: string;
    category: string;
    deliveryDate: string;
  }

  interface Option {
    id: string;
    label: string;
  }

  const pillClass =
    'inline-flex items-center rounded-full border border-border px-1 text-sm text-foreground';

  let modelOverrides = $state<ModelOverrides>({});
  let previousModelSnapshot: ModelSnapshot | null = null;

  const localScale = $derived.by(() => resolveOverride(modelOverrides.scale, model.scale ?? ''));
  const localEra = $derived.by(() => resolveOverride(modelOverrides.era, model.era ?? ''));
  const localCategory = $derived.by(() =>
    resolveOverride(modelOverrides.category, model.category ?? '')
  );
  const localDeliveryDate = $derived.by(() =>
    resolveOverride(modelOverrides.deliveryDate, model.delivery_date ?? '')
  );

  $effect(() => {
    const nextSnapshot = buildModelSnapshot(model);
    const previousSnapshot = previousModelSnapshot;

    if (previousSnapshot) {
      if (previousSnapshot.scale !== nextSnapshot.scale) modelOverrides.scale = undefined;
      if (previousSnapshot.era !== nextSnapshot.era) modelOverrides.era = undefined;
      if (previousSnapshot.category !== nextSnapshot.category) modelOverrides.category = undefined;
      if (previousSnapshot.deliveryDate !== nextSnapshot.deliveryDate)
        modelOverrides.deliveryDate = undefined;
    }

    previousModelSnapshot = nextSnapshot;
  });

  // ─────────────────────────────────────────────────────────────────────────
  // Derived
  // ─────────────────────────────────────────────────────────────────────────

  const availabilityLabel = $derived.by((): string | null => {
    switch (model.availability_status) {
      case 'ANNOUNCED':
        return m.constants_availability_status_announced();
      case 'AVAILABLE':
        return m.constants_availability_status_available();
      case 'CANCELLED':
        return m.constants_availability_status_cancelled();
      case 'DISCONTINUED':
        return m.constants_availability_status_discontinued();
      default:
        return null;
    }
  });

  // Power method display label
  const powerMethodLabel = $derived.by((): string => {
    if (!model.power_method) return '';
    const labels: Record<string, string> = {
      ac: 'AC',
      dc: 'DC',
      dcc: 'DCC',
      trix_express: 'TX'
    };
    return labels[model.power_method.toLowerCase()] ?? model.power_method.toUpperCase();
  });

  // Category options
  const categoryOptions: { id: string; label: string }[] = [
    { id: 'LOCOMOTIVES', label: m.category_value_locomotives() },
    { id: 'TRAIN_SETS', label: m.category_value_train_sets() },
    { id: 'STARTER_SETS', label: m.category_value_starter_sets() },
    { id: 'FREIGHT_CARS', label: m.category_value_freight_cars() },
    { id: 'PASSENGER_CARS', label: m.category_value_passenger_cars() },
    { id: 'ELECTRIC_MULTIPLE_UNITS', label: m.category_value_electric_multiple_units() },
    { id: 'RAILCARS', label: m.category_value_railcars() }
  ];

  // Scale options
  const scaleOptions = [
    { id: 'H0', label: 'H0 (1:87)' },
    { id: 'H0m', label: 'H0m (1:87)' },
    { id: 'H0e', label: 'H0e (1:87)' },
    { id: 'N', label: 'N (1:160)' },
    { id: 'TT', label: 'TT (1:120)' },
    { id: 'Z', label: 'Z (1:220)' },
    { id: 'G', label: 'G (1:22.5)' },
    { id: '1', label: '1 (1:32)' },
    { id: '0', label: '0 (1:43.5)' },
    { id: '00', label: '00 (1:76.2)' }
  ];

  // Era options
  const eraOptions = [
    'I',
    'II',
    'IIa',
    'IIb',
    'IIc',
    'III',
    'IIIa',
    'IIIb',
    'IV',
    'IVa',
    'IVb',
    'V',
    'Va',
    'Vb',
    'Vc',
    'VI'
  ].map((e) => ({ id: e, label: `${m.railway_model_field_era()} ${e}` }));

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
  // Scale & Era
  // ─────────────────────────────────────────────────────────────────────────

  async function saveScale(id: string) {
    await commands.updateRailwayModelClassification({
      railwayModelId: model.id,
      scale: id as Scale,
      epoch: null,
      category: null
    });
    modelOverrides.scale = id;
    await onModelUpdated?.();
  }

  async function saveEra(id: string) {
    await commands.updateRailwayModelClassification({
      railwayModelId: model.id,
      scale: null,
      epoch: id,
      category: null
    });
    modelOverrides.era = id;
    await onModelUpdated?.();
  }

  async function saveCategory(id: string) {
    await commands.updateRailwayModelClassification({
      railwayModelId: model.id,
      scale: null,
      epoch: null,
      category: id as Category
    });
    modelOverrides.category = id;
    await onModelUpdated?.();
  }

  async function saveDeliveryDate(value: string) {
    await commands.updateRailwayModelDeliveryDate({
      railwayModelId: model.id,
      deliveryDate: value || null
    });
    modelOverrides.deliveryDate = value;
    await onModelUpdated?.();
  }

  function resolveOverride<T>(override: T | undefined, fallback: T): T {
    return override !== undefined ? override : fallback;
  }

  function buildModelSnapshot(currentModel: RailwayModel): ModelSnapshot {
    return {
      scale: currentModel.scale ?? '',
      era: currentModel.era ?? '',
      category: currentModel.category ?? '',
      deliveryDate: currentModel.delivery_date ?? ''
    };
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

  const labelOf = (options: { id: string; label: string }[], id: string | null) =>
    options.find((option) => option.id === id)?.label ?? id;
</script>

{#snippet pill(
  label: string,
  value: string,
  options: Option[],
  onSelect: (id: string) => Promise<void>
)}
  {#if editable || value}
    <div class={pillClass}>
      <dt class="sr-only">{label}</dt>
      <dd>
        {#if editable}
          <BadgePicker value={value || '—'} {options} {onSelect} />
        {:else}
          <span class="px-1.5 py-0.5">{labelOf(options, value)}</span>
        {/if}
      </dd>
    </div>
  {/if}
{/snippet}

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

        <!-- The facts that identify a model at a glance -->
        <dl data-testid="specs" class="flex flex-wrap gap-2">
          {@render pill(m.railway_model_field_scale(), localScale, scaleOptions, saveScale)}
          {@render pill(m.railway_model_field_era(), localEra, eraOptions, saveEra)}
          {#if model.power_method}
            <div class={pillClass}>
              <dt class="sr-only">{m.form_new_model_power_method()}</dt>
              <dd class="px-1.5 py-0.5">{powerMethodLabel}</dd>
            </div>
          {/if}
          {@render pill(
            m.railway_model_field_category(),
            localCategory,
            categoryOptions,
            saveCategory
          )}
        </dl>
      </div>
    </div>
  </section>

  {@render beforeDetails?.()}

  <RollingStockSection {model} {editable} {onModelUpdated} {isWishlist} />

  <section class="rounded-lg border border-border bg-card p-4 pb-2" data-testid="about">
    <div class="mb-2 flex items-center justify-between gap-3">
      <h2 class="text-base font-semibold text-foreground">{m.railway_model_about()}</h2>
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
    <dl class="mt-3 divide-y divide-border px-1 text-sm">
      <div class="flex items-center justify-between gap-4 py-1.5">
        <dt class="text-muted-foreground">{m.railway_model_field_delivery_date()}</dt>
        <dd class="pr-1 text-right text-foreground">
          {#if editable}
            <InPlaceEdit
              value={localDeliveryDate}
              placeholder={m.form_new_model_delivery_date_placeholder()}
              onSave={saveDeliveryDate}
            />
          {:else}
            {model.delivery_date ?? '—'}
          {/if}
        </dd>
      </div>
      {#if availabilityLabel}
        <div class="flex items-center justify-between gap-4 py-2.5">
          <dt class="text-muted-foreground">{m.form_new_model_availability_status()}</dt>
          <dd class="text-right text-foreground">{availabilityLabel}</dd>
        </div>
      {/if}
      {#if showStatus}
        <div class="flex items-center justify-between gap-4 py-2.5">
          <dt class="text-muted-foreground">{m.railway_model_field_status()}</dt>
          <dd class="text-right text-foreground">
            {model.status === 'InCollection'
              ? m.collection_filter_status_active()
              : m.railway_model_status_wishlist()}
          </dd>
        </div>
      {/if}
    </dl>
  </section>
</div>

{#if isTextsDrawerOpen}
  <ModelTextsDrawer
    railwayModelId={model.id}
    onSaved={() => onModelUpdated?.()}
    onClose={() => (isTextsDrawerOpen = false)}
  />
{/if}
