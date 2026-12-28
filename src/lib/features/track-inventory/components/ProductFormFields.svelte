<script lang="ts">
  import { trackCodeLabel, trackTypeLabel } from '../utils/track-items';
  import * as m from '#lib/paraglide/messages.js';
  import X from '@lucide/svelte/icons/x';
  import type { ManufacturerId, TrackType, TrackCode } from '#lib/bindings.ts';
  import { FormInput, FormSelect } from '#lib/components/drawer/index.ts';
  import type { TrackProductErrors } from '../utils/track-product-form';
  import { localeState } from '#lib/state/locale.svelte.ts';

  interface Props {
    /** What is wrong with each field, shown next to it */
    errors?: TrackProductErrors;
    manufacturerId?: string;
    productCode?: string;
    description?: string;
    trackType?: TrackType;
    trackCode?: TrackCode;
    withRoadbed?: boolean;
    length?: number | null;
    radius?: number | null;
    submitting?: boolean;
    error?: string | null;
    manufacturers?: Array<{ id: ManufacturerId; name: string }>;
  }

  const trackTypes: TrackType[] = ['STRAIGHT', 'CURVE', 'TURNOUT', 'CROSSING', 'FLEX_TRACK'];
  const trackCodes: TrackCode[] = ['CODE_70', 'CODE_75', 'CODE_83', 'CODE_100'];

  let {
    errors = {},
    manufacturerId = $bindable(''),
    productCode = $bindable(''),
    description = $bindable(''),
    trackType = $bindable('STRAIGHT' as TrackType),
    trackCode = $bindable('CODE_83' as TrackCode),
    withRoadbed = $bindable(false),
    length = $bindable<number | null>(null),
    radius = $bindable<number | null>(null),
    submitting = false,
    error = null,
    manufacturers = []
  }: Props = $props();

  // Map manufacturers to { value, label }[] for FormSelect
  const manufacturerOptions = $derived(
    manufacturers.map((mfr) => ({ value: mfr.id, label: mfr.name }))
  );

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
    <FormSelect
      id="manufacturer-select"
      label={m.track_product_field_manufacturer()}
      options={manufacturerOptions}
      bind:value={manufacturerId}
      placeholder={m.wishlist_modal_manufacturer_placeholder()}
      error={errors.manufacturerId}
      disabled={submitting}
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

  {#if error}
    <div
      class="rounded-xl border border-destructive/20 bg-destructive/10 p-4 text-xs font-bold tracking-widest text-destructive uppercase"
    >
      {m.track_product_error_prefix()}: {error}
    </div>
  {/if}
</div>
