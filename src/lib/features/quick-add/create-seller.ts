import type { Seller } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { toaster } from '#lib/toaster.ts';
import { quickAddFailureMessage } from './failure-message';
import { QuickAddState } from './QuickAddState.svelte';

/** Creates a seller from the name typed in a list. The rest can be added in the settings. */
export async function createSellerNamed(
  name: string
): Promise<{ ok: true; seller: Seller } | { ok: false; message: string }> {
  const values = { name, websiteUrl: '', countryCode: '' };
  const result = await new QuickAddState().save('seller', values);
  if (!result.ok) {
    const message = quickAddFailureMessage(result.error, m.quick_add_entity_seller());
    return { ok: false, message };
  }
  const seller = result.data as Seller;
  toaster.success({ title: m.quick_add_seller_success({ name: seller.name }) });
  return { ok: true, seller };
}
