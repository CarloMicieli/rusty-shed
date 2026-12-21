<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { RailwayModel } from '$lib/types/railway-model';
  import * as AlertDialog from '$lib/components/ui/alert-dialog';
  import { toaster } from '$lib/toaster';
  import { clearCachedImage } from '$lib/state/image-cache';
  import BadgePicker from '$lib/components/BadgePicker.svelte';
  import InPlaceEdit from '$lib/components/InPlaceEdit.svelte';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { homeDir } from '@tauri-apps/api/path';
  import * as m from '$lib/paraglide/messages';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import { commands, type Scale, type Category } from '$lib/bindings';
  import ImageCropDialog from '$lib/components/model-details/ImageCropDialog.svelte';
  import RailwayModelCardHeader from '$lib/components/model-details/RailwayModelCardHeader.svelte';
  import RailwayModelImagePanel from '$lib/components/model-details/RailwayModelImagePanel.svelte';
  import RailwayModelTabsContainer from '$lib/components/model-details/RailwayModelTabsContainer.svelte';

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
    /** Shown after the main facts, before the detail tabs */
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

  // Crop dialog state — drop path
  let pendingDropFile = $state<File | null>(null);
  let dropBlobUrl = $state<string | null>(null);

  // Crop dialog state — browse path
  let pendingBrowsePath = $state<string | null>(null);

  let confirmingImageDelete = $state(false);

  // Incremented after each successful upload to bust the browser image cache
  let imageVersion = $state(0);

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
  ].map((e) => ({ id: e, label: e }));

  // ─────────────────────────────────────────────────────────────────────────
  // Image handling
  // ─────────────────────────────────────────────────────────────────────────

  async function handleBrowseImage() {
    try {
      const selected = await open({
        multiple: false,
        defaultPath: await homeDir().catch(() => undefined),
        filters: [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png', 'webp'] }]
      });
      if (selected && typeof selected === 'string') {
        pendingBrowsePath = selected;
      }
    } catch (err) {
      console.error('File selection error:', err);
      onError?.(m.upload_error_unknown());
    }
  }

  function handleImageDropped(file: File, blobUrl: string) {
    pendingDropFile = file;
    dropBlobUrl = blobUrl;
  }

  function handleImageSaved() {
    clearCachedImage(model.id);
    imageVersion++;
    onImageUploaded?.(`models/${model.manufacturer}_${model.product_code}`);
    void onModelUpdated?.();
  }

  async function handleDeleteImage() {
    try {
      await commands.deleteModelImage({ modelId: model.id });
    } catch (err) {
      console.error('Image deletion failed:', err);
      toaster.error(m.delete_image_error());
      return;
    }
    clearCachedImage(model.id);
    toaster.success(m.image_deleted());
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
  // Description save
  // ─────────────────────────────────────────────────────────────────────────

  async function saveDescription(value: string) {
    try {
      await commands.updateRailwayModelText({
        railwayModelId: model.id,
        field: 'Description',
        value,
        lang: getLocale()
      });
    } catch {
      onError?.(m.edit_save_error());
      throw new Error('Failed to save description');
    }
    await onModelUpdated?.();
  }
</script>

{#snippet modelFacts()}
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
{/snippet}

<div
  class="railway-model-card @container space-y-4 rounded-lg border border-border bg-card p-4 {className}"
>
  <RailwayModelImagePanel
    {model}
    {editable}
    {imageVersion}
    onBrowseImage={editable ? handleBrowseImage : undefined}
    onImageDropped={editable ? handleImageDropped : undefined}
    onDeleteImage={editable ? () => (confirmingImageDelete = true) : undefined}
    {onError}
  />

  <RailwayModelCardHeader
    {model}
    {editable}
    onDescriptionSave={editable ? saveDescription : undefined}
  />

  <!-- The facts that identify a model at a glance; everything else is one step away -->
  <dl
    data-testid="specs"
    class="grid grid-cols-2 gap-x-4 gap-y-3 border-y border-border py-3 @md:grid-cols-4"
  >
    <div class="min-w-0">
      <dt class="text-xs text-muted-foreground">{m.railway_model_field_category()}</dt>
      <dd class="text-sm text-foreground">
        {#if editable}
          <div class="-mx-1.5">
            <BadgePicker
              value={localCategory || '—'}
              options={categoryOptions}
              onSelect={saveCategory}
            />
          </div>
        {:else}
          {model.category ?? '—'}
        {/if}
      </dd>
    </div>
    <div class="min-w-0">
      <dt class="text-xs text-muted-foreground">{m.railway_model_field_scale()}</dt>
      <dd class="text-sm text-foreground">
        {#if editable}
          <div class="-mx-1.5">
            <BadgePicker value={localScale || '—'} options={scaleOptions} onSelect={saveScale} />
          </div>
        {:else}
          {model.scale ?? '—'}
        {/if}
      </dd>
    </div>
    <div class="min-w-0">
      <dt class="text-xs text-muted-foreground">{m.railway_model_field_era()}</dt>
      <dd class="text-sm text-foreground">
        {#if editable}
          <div class="-mx-1.5">
            <BadgePicker value={localEra || '—'} options={eraOptions} onSelect={saveEra} />
          </div>
        {:else}
          {model.era ?? '—'}
        {/if}
      </dd>
    </div>
    {#if model.power_method}
      <div class="min-w-0">
        <dt class="text-xs text-muted-foreground">{m.form_new_model_power_method()}</dt>
        <dd class="py-0.5 text-sm text-foreground">{powerMethodLabel}</dd>
      </div>
    {/if}
  </dl>

  {@render beforeDetails?.()}

  <div data-testid="tabs-box">
    <RailwayModelTabsContainer
      {model}
      {editable}
      {onModelUpdated}
      {onError}
      {isWishlist}
      {modelFacts}
    />
  </div>

  <AlertDialog.Root bind:open={confirmingImageDelete}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.confirm_delete_image_title()}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.confirm_delete_image_description()}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action
          onclick={() => {
            confirmingImageDelete = false;
            void handleDeleteImage();
          }}
        >
          {m.delete_image()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>

  <!-- ═══ Crop dialogs ════════════════════════════════════════════════════ -->
  <!-- Crop dialog — drop path -->
  <ImageCropDialog
    open={pendingDropFile !== null}
    imageSrc={dropBlobUrl ?? ''}
    fileName={pendingDropFile?.name ?? 'image.jpg'}
    modelId={model.id}
    onSaveSuccess={() => {
      pendingDropFile = null;
      dropBlobUrl = null;
      handleImageSaved();
    }}
    onCancel={() => {
      pendingDropFile = null;
      dropBlobUrl = null;
    }}
  />

  <!-- Crop dialog — browse path -->
  <ImageCropDialog
    open={pendingBrowsePath !== null}
    imageSrc={pendingBrowsePath ? convertFileSrc(pendingBrowsePath) : ''}
    fileName={pendingBrowsePath ? (pendingBrowsePath.split('/').pop() ?? 'image.jpg') : 'image.jpg'}
    modelId={model.id}
    onSaveSuccess={() => {
      pendingBrowsePath = null;
      handleImageSaved();
    }}
    onCancel={() => {
      pendingBrowsePath = null;
    }}
  />
</div>
