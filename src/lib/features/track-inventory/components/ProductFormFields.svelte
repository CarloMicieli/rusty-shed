<script lang="ts">
  import { createManufacturerNamed } from '#lib/features/quick-add/index.ts';
  import type { ManufacturerChoice } from '#lib/utils/favourite-options.ts';
  import { trackCodeLabel, trackTypeLabel } from '../utils/track-items';
  import * as m from '#lib/paraglide/messages.js';
  import X from '@lucide/svelte/icons/x';
  import type { PowerMethod, Scale, TrackType, TrackCode } from '#lib/bindings.ts';
  import { FormInput, FormSelect, ManufacturerSelect } from '#lib/components/drawer/index.ts';
  import type { TrackProductErrors } from '../utils/track-product-form';
  import { Textarea } from '#lib/components/ui/textarea/index.ts';
  import { languageName, type ReferenceText } from '#lib/utils/localized-text.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { powerMethodOptions, scaleOptions } from '#lib/utils/enum-options.ts';

  interface Props {
    /** What is wrong with each field, shown next to it */
    errors?: TrackProductErrors;
    manufacturerId?: string;
    productCode?: string;
    description?: string;
    details?: string;
    /** The details in another language, shown in place of those that are missing */
    detailsFallback?: ReferenceText;
    trackType?: TrackType;
    trackCode?: TrackCode;
    withRoadbed?: boolean;
    length?: number | null;
    radius?: number | null;
    /** Empty when it is not known, like the power method */
    scale?: Scale | '';
    powerMethod?: PowerMethod | '';
    submitting?: boolean;
    manufacturers?: ManufacturerChoice[];
  }

  const trackTypes: TrackType[] = ['STRAIGHT', 'CURVE', 'TURNOUT', 'CROSSING', 'FLEX_TRACK'];
  const trackCodes: TrackCode[] = ['CODE_70', 'CODE_75', 'CODE_83', 'CODE_100'];

  let {
    errors = {},
    manufacturerId = $bindable(''),
    productCode = $bindable(''),
    description = $bindable(''),
    details = $bindable(''),
    detailsFallback,
    trackType = $bindable('STRAIGHT' as TrackType),
    trackCode = $bindable('CODE_83' as TrackCode),
    withRoadbed = $bindable(false),
    length = $bindable<number | null>(null),
    radius = $bindable<number | null>(null),
    scale = $bindable<Scale | ''>(''),
    powerMethod = $bindable<PowerMethod | ''>(''),
    submitting = false,
    manufacturers = []
  }: Props = $props();

  const trackTypeOptions = $derived.by(() => {
    const locale = localeState.activeLocale;
    if (locale === 'it') {
      return trackTypes.map((type) => ({ value: type, label: trackTypeLabel(type) }));
    }
    return trackTypes.map((type) => ({ value: type, label: trackTypeLabel(type) }));
  });

  const trackCodeOptions = $derived.by(() => {
    const locale = localeState.activeLocale;
    if (locale === 'it') {
      return trackCodes.map((code) => ({ value: code, label: trackCodeLabel(code) }));
    }
    return trackCodes.map((code) => ({ value: code, label: trackCodeLabel(code) }));
  });

  const notSpecified = $derived({ value: '', label: m.track_product_not_specified() });

  const getTrackTypeValue = () => trackType;
  const getTrackCodeValue = () => trackCode;

  function setTrackTypeValue(value: string | null): void {
    if (value) trackType = value as TrackType;
  }

  function setTrackCodeValue(value: string | null): void {
    if (value) trackCode = value as TrackCode;
  }
</script>

<div class="space-y-8">
  <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
    <!-- Manufacturer -->
    <ManufacturerSelect
      id="manufacturer-select"
      label={m.track_product_field_manufacturer()}
      {manufacturers}
      bind:manufacturerId
      error={errors.manufacturerId}
      disabled={submitting}
      onCreate={createManufacturerNamed}
      required
    />

    <!-- Product Code -->
    <FormInput
      id="product-code-input"
      label={m.track_product_field_product_code()}
      bind:value={productCode}
      placeholder={m.wishlist_modal_product_code_placeholder()}
      error={errors.productCode}
      disabled={submitting}
      required
    />
  </div>

  <!-- Description -->
  <FormInput
    id="track-description-input"
    label={m.track_product_field_description()}
    bind:value={description}
    placeholder={m.track_product_field_description_placeholder()}
    error={errors.description}
    disabled={submitting}
    required
  />

  <!-- Details -->
  <div class="space-y-1">
    <label for="track-details-input" class="text-[10px] font-bold text-muted-foreground uppercase">
      {m.track_product_field_details()}
    </label>
    <Textarea
      id="track-details-input"
      class="min-h-28 rounded-sm bg-background"
      bind:value={details}
      placeholder={detailsFallback?.text}
      aria-describedby={detailsFallback ? 'track-details-hint' : undefined}
      disabled={submitting}
    />
    {#if detailsFallback}
      <p id="track-details-hint" class="text-xs text-muted-foreground">
        {m.track_product_details_fallback({ language: languageName(detailsFallback.lang) })}
      </p>
    {/if}
  </div>

  <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
    <!-- Track Type -->
    <FormSelect
      id="track-type-select"
      label={m.track_product_field_track_type()}
      options={trackTypeOptions}
      bind:value={getTrackTypeValue, setTrackTypeValue}
      disabled={submitting}
      required
    />

    <!-- Track Code -->
    <FormSelect
      id="track-code-select"
      label={m.track_product_field_track_code()}
      options={trackCodeOptions}
      bind:value={getTrackCodeValue, setTrackCodeValue}
      disabled={submitting}
      required
    />

    <!-- Scale -->
    <FormSelect
      id="track-scale-select"
      label={m.track_product_field_scale()}
      options={scaleOptions()}
      emptyOption={notSpecified}
      placeholder={notSpecified.label}
      bind:value={scale}
      disabled={submitting}
      isSearchable
    />

    <!-- Power Method -->
    <FormSelect
      id="track-power-method-select"
      label={m.track_product_field_power_method()}
      options={powerMethodOptions()}
      emptyOption={notSpecified}
      placeholder={notSpecified.label}
      bind:value={powerMethod}
      disabled={submitting}
      isSearchable
    />
  </div>

  <div class="grid grid-cols-1 gap-6 sm:grid-cols-3">
    <!-- Length -->
    <FormInput
      id="track-length-input"
      type="number"
      min="0.01"
      step="0.01"
      label={m.track_product_field_length_mm()}
      bind:value={length}
      placeholder={m.placeholder_amount()}
      error={errors.length}
      disabled={submitting}
    />

    <!-- Radius -->
    <FormInput
      id="track-radius-input"
      type="number"
      min="0.01"
      step="0.01"
      label={m.track_product_field_radius_mm()}
      bind:value={radius}
      placeholder={m.placeholder_amount()}
      error={errors.radius}
      disabled={submitting}
    />

    <!-- With Roadbed -->
    <div class="flex items-center justify-center">
      <label class="group flex cursor-pointer items-center gap-3">
        <div class="relative flex items-center justify-center">
          <input
            type="checkbox"
            bind:checked={withRoadbed}
            disabled={submitting}
            class="peer absolute h-6 w-6 cursor-pointer rounded-lg opacity-0"
          />
          <div
            class="h-6 w-6 rounded-lg border-2 border-border bg-background transition-all peer-checked:border-primary peer-checked:bg-primary"
          ></div>
          <X
            size={14}
            class="absolute scale-150 rotate-45 text-black opacity-0 transition-all peer-checked:opacity-100"
          />
        </div>
        <span
          class="text-[10px] font-bold tracking-widest text-muted-foreground uppercase transition-colors group-hover:text-foreground"
        >
          {m.track_product_field_with_roadbed()}
        </span>
      </label>
    </div>
  </div>
</div>
