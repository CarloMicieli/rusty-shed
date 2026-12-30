import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { createManufacturer, createRailwayCompany, createSeller } from './services/QuickAddService';
import type { QuickAddEntity, QuickAddTarget, QuickAddValues } from './types';

/** The saving of a manufacturer, a railway company or a seller */
export class QuickAddState {
  #isSaving = $state(false);

  get isSaving(): boolean {
    return this.#isSaving;
  }

  /** Creates it, unless the caller saves it in another way */
  async save(
    target: QuickAddTarget,
    values: QuickAddValues,
    onSubmit?: (values: QuickAddValues) => Promise<SafeResult<QuickAddEntity>>
  ): Promise<SafeResult<QuickAddEntity>> {
    // A seller is also a buyer
    const create = {
      manufacturer: createManufacturer,
      railwayCompany: createRailwayCompany,
      seller: createSeller,
      buyer: createSeller
    }[target];
    this.#isSaving = true;
    const result = await logged<QuickAddEntity>(
      `[QuickAdd] Failed to save a ${target}`,
      (onSubmit ?? create)(values)
    );
    this.#isSaving = false;
    return result;
  }
}
