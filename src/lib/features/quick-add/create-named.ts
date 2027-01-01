import type { Manufacturer, Seller } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { toaster } from '#lib/toaster.ts';
import { quickAddFailureMessage } from './failure-message';
import { QuickAddState } from './QuickAddState.svelte';
import type { QuickAddEntity } from './types';

type Created<T> = { ok: true; created: T } | { ok: false; message: string };

async function createNamed(
  target: 'manufacturer' | 'seller',
  name: string,
  entity: string
): Promise<Created<QuickAddEntity>> {
  const values = { name, websiteUrl: '', countryCode: '' };
  const result = await new QuickAddState().save(target, values);
  return result.ok
    ? { ok: true, created: result.data }
    : { ok: false, message: quickAddFailureMessage(result.error, entity) };
}

/** Creates a seller from the name typed in a list. The rest can be added in the settings. */
export async function createSellerNamed(name: string): Promise<Created<Seller>> {
  const result = await createNamed('seller', name, m.quick_add_entity_seller());
  if (!result.ok) return result;
  const created = result.created as Seller;
  toaster.success({ title: m.quick_add_seller_success({ name: created.name }) });
  return { ok: true, created };
}

/** Creates a manufacturer from the name typed in a list. The rest can be added in the settings. */
export async function createManufacturerNamed(name: string): Promise<Created<Manufacturer>> {
  const result = await createNamed('manufacturer', name, m.quick_add_entity_manufacturer());
  if (!result.ok) return result;
  const created = result.created as Manufacturer;
  toaster.success({ title: m.quick_add_manufacturer_success({ name: created.name }) });
  return { ok: true, created };
}
