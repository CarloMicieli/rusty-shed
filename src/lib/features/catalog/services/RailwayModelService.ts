import {
  commands,
  type RailwayModelId,
  type RailwayModelTranslations_Serialize,
  type UpdateRailwayModelClassificationArgs_Deserialize,
  type UpdateRailwayModelTextArgs,
  type UpdateRailwayModelTextsArgs_Deserialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** The texts of a model in every language; null when there is no such model */
export function getTranslations(
  modelId: RailwayModelId
): Promise<SafeResult<RailwayModelTranslations_Serialize | null>> {
  return safeCmd(() => commands.getRailwayModelTranslations(modelId));
}

/** Replaces the texts of a model in every language */
export function updateTexts(
  args: UpdateRailwayModelTextsArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRailwayModelTexts(args));
}

/** Changes one text in one language */
export function updateText(args: UpdateRailwayModelTextArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRailwayModelText(args));
}

/** Changes what is given, and keeps the rest */
export function updateClassification(
  args: UpdateRailwayModelClassificationArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() =>
    commands.updateRailwayModelClassification({
      scale: null,
      epoch: null,
      category: null,
      powerMethod: null,
      availabilityStatus: null,
      ...args
    })
  );
}

/** Null clears the date */
export function updateDeliveryDate(
  railwayModelId: RailwayModelId,
  deliveryDate: string | null
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRailwayModelDeliveryDate({ railwayModelId, deliveryDate }));
}

/** The length of the whole set; null clears it */
export function updateTotalLength(
  railwayModelId: RailwayModelId,
  totalLengthMillimeters: number | null
): Promise<SafeResult<null>> {
  return safeCmd(() =>
    commands.updateRailwayModelTotalLength({ railwayModelId, totalLengthMillimeters })
  );
}
