<script lang="ts">
  import type { CreateManufacturer } from '#lib/utils/favourite-options.ts';
  import type { StoredModel } from '#lib/utils/catalogue-extras.ts';
  import type { Snippet } from 'svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { DrawerSectionCard, ModelDetails } from '#lib/components/drawer/index.ts';
  import type { Manufacturer } from '#lib/bindings.ts';

  interface Props {
    manufacturerId: string | null;
    productCode: string;
    description: string;
    category: string | null;
    scale: string | null;
    powerMethod: string | null;
    epoch: string | null;
    manufacturers: Manufacturer[];
    errors?: {
      manufacturerId?: string;
      productCode?: string;
      description?: string;
      category?: string;
      scale?: string;
      powerMethod?: string;
      epoch?: string;
    };
    isLoading?: boolean;
    disabled?: boolean;
    /** Set when the model is stored already: what is known of it is only shown */
    stored?: StoredModel | null;
    onQuickAddManufacturer?: () => void;
    onCreateManufacturer: CreateManufacturer;
    /** Shown right below the manufacturer and the product code */
    lookup?: Snippet;
  }

  let {
    manufacturerId = $bindable<string | null>(),
    productCode = $bindable(),
    description = $bindable(),
    category = $bindable<string | null>(),
    scale = $bindable<string | null>(),
    powerMethod = $bindable<string | null>(),
    epoch = $bindable<string | null>(),
    manufacturers,
    errors = {},
    isLoading = false,
    disabled = false,
    stored = null,
    onQuickAddManufacturer,
    onCreateManufacturer,
    lookup
  }: Props = $props();
</script>

<DrawerSectionCard label={m.drawer_section_model_info()}>
  <ModelDetails
    bind:manufacturerId
    bind:productCode
    bind:description
    bind:category
    bind:scale
    bind:powerMethod
    bind:epoch
    {manufacturers}
    {isLoading}
    {disabled}
    {stored}
    {onQuickAddManufacturer}
    {onCreateManufacturer}
    {lookup}
    {errors}
  />
</DrawerSectionCard>
