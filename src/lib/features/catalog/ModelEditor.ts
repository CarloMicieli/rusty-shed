import type {
  Language,
  RailwayModelId,
  RailwayModelTextField,
  UpdateRailwayModelClassificationArgs_Deserialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/RailwayModelService';

/**
 * Changes the model on the page in place; its vehicles have the `RollingStockEditor`.
 *
 * The page is asked to load the model again once a change is saved.
 */
export class ModelEditor {
  readonly #getModelId: () => RailwayModelId;
  readonly #onModelUpdated: () => Promise<void> | void;

  constructor(getModelId: () => RailwayModelId, onModelUpdated: () => Promise<void> | void) {
    this.#getModelId = getModelId;
    this.#onModelUpdated = onModelUpdated;
  }

  saveText(field: RailwayModelTextField, value: string, lang: Language) {
    return this.#save(
      'text',
      service.updateText({ railwayModelId: this.#getModelId(), field, value, lang })
    );
  }

  saveClassification(
    change: Omit<UpdateRailwayModelClassificationArgs_Deserialize, 'railwayModelId'>
  ) {
    return this.#save(
      'classification',
      service.updateClassification({ railwayModelId: this.#getModelId(), ...change })
    );
  }

  saveDeliveryDate(deliveryDate: string | null) {
    return this.#save(
      'delivery date',
      service.updateDeliveryDate(this.#getModelId(), deliveryDate)
    );
  }

  saveTotalLength(millimeters: number | null) {
    return this.#save('total length', service.updateTotalLength(this.#getModelId(), millimeters));
  }

  async #save(what: string, change: Promise<SafeResult<null>>): Promise<SafeResult<null>> {
    const result = await logged(`[Catalog] Failed to save the ${what} of the model`, change);
    if (result.ok) await this.#onModelUpdated();
    return result;
  }
}
