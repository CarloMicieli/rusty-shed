import {
  commands,
  type Decoder,
  type Manufacturer,
  type RecordPurchaseArgs,
  type SellerView
} from '#lib/bindings.ts';
import type { SelectOption } from '#lib/types/select-option.ts';
import {
  createSceneryInventory,
  getSceneryInventories,
  getSceneryProducts,
  sceneryTitle
} from '#lib/features/scenery-inventory/index.ts';
import { getSpareProducts, spareProductTitle } from '#lib/features/spare-parts/index.ts';
import {
  createTrackInventory,
  getTrackInventories,
  getTrackProducts,
  trackTitle
} from '#lib/features/track-inventory/index.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** The products that are kept in inventories */
export type StockKind = 'TRACK' | 'SCENERY';
/** The products that can be created during a purchase, apart from the publications */
export type CreatedKind = StockKind | 'SPARE_PART';

export interface PurchaseChoices {
  manufacturers: Manufacturer[];
  sellers: SellerView[];
  decoders: Decoder[];
}

export function getPurchaseChoices(): Promise<SafeResult<PurchaseChoices>> {
  return safeCmd(async () => {
    const [manufacturers, sellers, decoders] = await Promise.all([
      commands.getManufacturers(),
      commands.getSellers(),
      commands.getDecoders()
    ]);
    return { manufacturers, sellers, decoders };
  });
}

export function getDecoders(): Promise<SafeResult<Decoder[]>> {
  return safeCmd(() => commands.getDecoders());
}

function toOptions<T>(
  result: SafeResult<T[]>,
  toOption: (one: T) => SelectOption
): SafeResult<SelectOption[]> {
  return result.ok ? { ok: true, data: result.data.map(toOption) } : result;
}

export async function getProducts(kind: CreatedKind): Promise<SafeResult<SelectOption[]>> {
  switch (kind) {
    case 'TRACK':
      return toOptions(await getTrackProducts(), (product) => ({
        value: product.track_id,
        label: trackTitle(product)
      }));
    case 'SCENERY':
      return toOptions(await getSceneryProducts(), (product) => ({
        value: product.id,
        label: sceneryTitle(product)
      }));
    case 'SPARE_PART':
      return toOptions(await getSpareProducts(), (product) => ({
        value: product.id,
        label: spareProductTitle(product)
      }));
  }
}

export async function getInventories(kind: StockKind): Promise<SafeResult<SelectOption[]>> {
  const toOption = ({ id, name }: { id: string; name: string }) => ({ value: id, label: name });
  return kind === 'TRACK'
    ? toOptions(await getTrackInventories(), toOption)
    : toOptions(await getSceneryInventories(), toOption);
}

/** Returns the id of the new inventory */
export function createInventory(
  kind: StockKind,
  name: string,
  description: string
): Promise<SafeResult<string>> {
  const args = { name, description: description || null };
  return kind === 'TRACK' ? createTrackInventory(args) : createSceneryInventory(args);
}

/** Records all the items or, when one is refused, none */
export function recordPurchase(args: RecordPurchaseArgs): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.recordPurchase(args));
}
