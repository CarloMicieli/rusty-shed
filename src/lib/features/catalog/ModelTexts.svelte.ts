import type {
  RailwayModelId,
  RailwayModelTranslations_Serialize,
  UpdateRailwayModelTextsArgs_Deserialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/RailwayModelService';

/** The texts of a model in every language */
export class ModelTexts {
  #texts = $state.raw<RailwayModelTranslations_Serialize | null>(null);
  #request = 0;

  /** Null until they are loaded for this model */
  of(modelId: RailwayModelId): RailwayModelTranslations_Serialize | null {
    return this.#texts?.railwayModelId === modelId ? this.#texts : null;
  }

  async load(
    modelId: RailwayModelId
  ): Promise<SafeResult<RailwayModelTranslations_Serialize | null>> {
    const request = ++this.#request;
    const result = await logged(
      '[Catalog] Failed to load the texts of the model',
      service.getTranslations(modelId)
    );
    if (result.ok && request === this.#request) this.#texts = result.data;
    return result;
  }

  save(args: UpdateRailwayModelTextsArgs_Deserialize): Promise<SafeResult<null>> {
    return logged('[Catalog] Failed to save the texts of the model', service.updateTexts(args));
  }
}
