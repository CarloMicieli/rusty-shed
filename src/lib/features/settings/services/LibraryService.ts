import { commands, type Manufacturer, type Seller } from '#lib/bindings.ts';
import type { QuickAddValues } from '#lib/features/quick-add/index.ts';
import type { LibraryEntityRow } from '#lib/services/entityLibrary.ts';
import { mapFormToUpdatePayload } from '#lib/services/sellerAdapter.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

const cleaned = ({ name, websiteUrl, countryCode }: QuickAddValues) => ({
  name: name.trim(),
  websiteUrl: websiteUrl.trim() || null,
  countryCode: countryCode.trim().toUpperCase() || null
});

export function updateManufacturer(
  { id }: LibraryEntityRow,
  values: QuickAddValues
): Promise<SafeResult<Manufacturer>> {
  return safeCmd(() => commands.updateManufacturer({ id, ...cleaned(values) }));
}

export function updateSeller(
  { id, seller }: LibraryEntityRow,
  values: QuickAddValues
): Promise<SafeResult<Seller>> {
  // The update replaces the whole seller: start from the stored values the form doesn't show
  const payload = mapFormToUpdatePayload({
    sellerType: 'SHOP',
    ...seller,
    id,
    ...cleaned(values)
  });
  return safeCmd(() => commands.updateSeller(payload));
}
