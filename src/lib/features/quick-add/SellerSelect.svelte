<script lang="ts">
  /** The seller of a purchase: one of the list, or a new one whose name is typed */
  import type { Component } from 'svelte';
  import type { Seller } from '#lib/bindings.ts';
  import { FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { CreateOption } from '#lib/types/select-option.ts';
  import { sellerOptions } from '#lib/utils/favourite-options.ts';
  import { createSellerNamed } from './create-named';

  interface Props {
    id: string;
    sellers: { id: string; name: string; isFavourite?: boolean }[];
    /** Empty or null when the seller is not known */
    value: string | null;
    label?: string;
    icon?: Component<{ size?: number; class?: string }>;
    error?: string;
    disabled?: boolean;
    /** Opens the form that asks for more than the name */
    onQuickAdd?: () => void;
  }

  let {
    id,
    sellers,
    value = $bindable(),
    label = m.track_purchase_field_seller(),
    icon,
    error,
    disabled = false,
    onQuickAdd
  }: Props = $props();

  let created = $state.raw<Seller[]>([]);

  // The form may have read the sellers again since
  const choices = $derived([
    ...sellers,
    ...created.filter((seller) => !sellers.some(({ id }) => id === seller.id))
  ]);

  const handleCreate: CreateOption = async (name) => {
    const result = await createSellerNamed(name);
    if (!result.ok) return result;
    created = [...created, result.created];
    return { ok: true, value: result.created.id };
  };
</script>

<FormSelect
  {id}
  {label}
  options={sellerOptions(choices)}
  bind:value
  emptyOption={{ value: '', label: m.track_purchase_field_no_seller() }}
  {icon}
  {error}
  {disabled}
  {onQuickAdd}
  quickAddLabel={m.quick_add_drawer_title_seller()}
  onCreate={handleCreate}
  isSearchable
/>
