<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import type { Currency, SellerView } from '#lib/bindings.ts';
  import { FormCurrency, FormPrice } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { SellerSelect } from '#lib/features/quick-add/index.ts';
  import { getPublicationsContext } from '../PublicationsState.svelte';

  interface Props {
    price: number | null;
    currency: Currency;
    /** Empty when the seller is not known */
    sellerId: string;
    /** The name of the chosen seller, shown until all of them are loaded */
    sellerName?: string;
    priceError?: string;
    isRequired?: boolean;
    disabled?: boolean;
    onSellersFailed: () => void;
  }

  let {
    price = $bindable(),
    currency = $bindable(),
    sellerId = $bindable(),
    sellerName = '',
    priceError,
    isRequired = false,
    disabled = false,
    onSellersFailed
  }: Props = $props();

  const id = $props.id();
  const publications = getPublicationsContext();
  let sellers = $state.raw<Pick<SellerView, 'id' | 'name'>[]>(
    untrack(() => (sellerId ? [{ id: sellerId, name: sellerName }] : []))
  );

  onMount(async () => {
    const result = await publications.loadSellers();
    if (result.ok) sellers = result.data;
    else onSellersFailed();
  });
</script>

<FormPrice
  id={`${id}-price`}
  label={m.publications_purchase_price()}
  bind:value={price}
  symbol={regionalManager.getCurrencySymbol(currency)}
  placeholder={m.placeholder_amount()}
  error={priceError}
  {disabled}
  required={isRequired}
/>
<FormCurrency id={`${id}-currency`} bind:value={currency} {disabled} />
<SellerSelect id={`${id}-seller`} {sellers} bind:value={sellerId} {disabled} />
