import { commands } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import adapter, { type FormSeller } from './sellerAdapter';

export function getSellers(): Promise<SafeResult<FormSeller[]>> {
  return safeCmd(async () => {
    const rows = await commands.getSellers();
    return rows.map((row) => adapter.mapSellerToForm(row));
  });
}

export function getSellerById(id: string): Promise<SafeResult<FormSeller | null>> {
  return safeCmd(async () => {
    const row = await commands.getSellerById(id);
    return row ? adapter.mapSellerToForm(row) : null;
  });
}

export function createSeller(form: FormSeller): Promise<SafeResult<FormSeller>> {
  return safeCmd(async () =>
    adapter.mapSellerToForm(await commands.createSeller(adapter.mapFormToCreatePayload(form)))
  );
}

export function updateSeller(form: FormSeller): Promise<SafeResult<FormSeller>> {
  return safeCmd(async () =>
    adapter.mapSellerToForm(await commands.updateSeller(adapter.mapFormToUpdatePayload(form)))
  );
}

export function deleteSeller(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteSeller(id));
}

export default {
  getSellers,
  getSellerById,
  createSeller,
  updateSeller,
  deleteSeller
};
