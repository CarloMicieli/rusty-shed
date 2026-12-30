<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import type { Manufacturer } from '#lib/bindings.ts';
  import { manufacturerOptions } from '#lib/utils/favourite-options.ts';
  import FormSelect from './FormSelect.svelte';

  interface Props {
    manufacturerId: string | null;
    manufacturers: Manufacturer[];
    isLoading?: boolean;
    disabled?: boolean;
    error?: string;
    required?: boolean;
    id?: string;
    onQuickAdd?: () => void;
  }

  let {
    manufacturerId = $bindable<string | null>(),
    manufacturers,
    isLoading = false,
    disabled = false,
    error,
    required = false,
    id = 'manufacturer-select',
    onQuickAdd
  }: Props = $props();
</script>

<FormSelect
  {id}
  label={m.wishlist_modal_manufacturer()}
  options={manufacturerOptions(manufacturers)}
  bind:value={manufacturerId}
  placeholder={isLoading ? m.wishlist_modal_loading() : m.wishlist_modal_manufacturer_placeholder()}
  isSearchable
  disabled={disabled || isLoading}
  {error}
  {required}
  {onQuickAdd}
  quickAddLabel={m.quick_add_drawer_title_manufacturer()}
/>
