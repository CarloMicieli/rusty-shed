import {
  commands,
  type Decoder,
  type DecoderPurchaseArgs,
  type DecoderPurchaseView,
  type DecoderStockView,
  type DigitalRollingStockView,
  type DigitalSummary,
  type InstallableRollingStockView,
  type Manufacturer,
  type NewDecoderArgs,
  type SellerView
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Everything the digital page shows, as the backend has it */
export interface Roster {
  summary: DigitalSummary;
  digital: DigitalRollingStockView[];
  installable: InstallableRollingStockView[];
  inventory: DecoderStockView[];
  purchases: DecoderPurchaseView[];
}

/** A decoder with the name of its manufacturer */
export type NamedDecoder = Decoder & { manufacturer: string };

export function getRoster(): Promise<SafeResult<Roster>> {
  return safeCmd(async () => {
    const lang = getLocale();
    const [summary, digital, installable, inventory, purchases] = await Promise.all([
      commands.getDigitalSummary(),
      commands.getDigitalRollingStocks(lang),
      commands.getInstallableRollingStocks(lang),
      commands.getDecoderInventory(),
      commands.getDecoderPurchases()
    ]);
    return { summary, digital, installable, inventory, purchases };
  });
}

/** Every known decoder, whether or not it is in stock */
export function getNamedDecoders(): Promise<SafeResult<NamedDecoder[]>> {
  return safeCmd(async () => {
    const [decoders, manufacturers] = await Promise.all([
      commands.getDecoders(),
      commands.getManufacturers()
    ]);
    const names = new Map(manufacturers.map(({ id, name }) => [id, name]));
    return decoders.map((decoder) => ({
      ...decoder,
      manufacturer: names.get(decoder.manufacturerId) ?? decoder.manufacturerId
    }));
  });
}

export function getManufacturers(): Promise<SafeResult<Manufacturer[]>> {
  return safeCmd(() => commands.getManufacturers());
}

/** Adds a decoder that the app does not come with, and returns its id */
export function createDecoder(decoder: NewDecoderArgs): Promise<SafeResult<string>> {
  return safeCmd(() => commands.createDecoder(decoder));
}

export function getSellers(): Promise<SafeResult<SellerView[]>> {
  return safeCmd(() => commands.getSellers());
}

/** Gives an address to a vehicle that has none, with its decoder if it is known */
export function installDecoder(
  ownedRollingStockId: string,
  decoderId: string | null,
  dccAddress: number
): Promise<SafeResult<void>> {
  return safeCmd(async () => {
    await commands.newDigitalRollingStock({ ownedRollingStockId, dccAddress, decoderId });
  });
}

/** Changes the decoder and the address, or none when one is refused. Null clears the address. */
export function updateDecoder(
  id: string,
  decoderId: string | null,
  dccAddress: number | null
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateDigitalRollingStock({ id, decoderId, dccAddress }));
}

export function removeDecoder(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.removeDecoder({ id }));
}

/** Updates the purchase with the id, or adds one without it */
export function saveDecoderPurchase(
  id: string | null,
  purchase: DecoderPurchaseArgs
): Promise<SafeResult<void>> {
  return safeCmd(async () => {
    if (id === null) await commands.addDecoderPurchase(purchase);
    else await commands.updateDecoderPurchase(id, purchase);
  });
}

export function deleteDecoderPurchase(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteDecoderPurchase(id));
}
