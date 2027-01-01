<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import type { CreateOption } from '#lib/types/select-option.ts';
  import {
    manufacturerOptions,
    type CreateManufacturer,
    type ManufacturerChoice
  } from '#lib/utils/favourite-options.ts';
  import FormSelect from './FormSelect.svelte';

  interface Props {
    manufacturerId: string | null;
    manufacturers: ManufacturerChoice[];
    label?: string;
    isLoading?: boolean;
    disabled?: boolean;
    error?: string;
    required?: boolean;
    id?: string;
    /** Opens the form that asks for more than the name */
    onQuickAdd?: () => void;
    /** Saves one whose name is typed in the list. A refusal says why. */
    onCreate: CreateManufacturer;
  }

  let {
    manufacturerId = $bindable<string | null>(),
    manufacturers,
    label = m.wishlist_modal_manufacturer(),
    isLoading = false,
    disabled = false,
    error,
    required = false,
    id = 'manufacturer-select',
    onQuickAdd,
    onCreate
  }: Props = $props();

  let created = $state.raw<ManufacturerChoice[]>([]);

  // The form may have them already, or have read them again since
  const choices = $derived([
    ...manufacturers,
    ...created.filter((one) => !manufacturers.some(({ id }) => id === one.id))
  ]);

  const handleCreate: CreateOption = async (name) => {
    const result = await onCreate(name);
    if (!result.ok) return result;
    created = [...created, result.created];
    return { ok: true, value: result.created.id };
  };
</script>

<FormSelect
  {id}
  {label}
  options={manufacturerOptions(choices)}
  bind:value={manufacturerId}
  placeholder={isLoading ? m.wishlist_modal_loading() : m.wishlist_modal_manufacturer_placeholder()}
  isSearchable
  disabled={disabled || isLoading}
  {error}
  {required}
  {onQuickAdd}
  onCreate={handleCreate}
  quickAddLabel={m.quick_add_drawer_title_manufacturer()}
/>
