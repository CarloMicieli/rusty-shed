import type { TrainFormationSummary } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { epochMeetsYears, epochsMeet } from '#lib/utils/epochs.ts';
import { yearRange } from './formation-vehicles';

/** When a formation ran, as far as it is known */
export type FormationPeriod = Pick<TrainFormationSummary, 'epoch' | 'start_year' | 'end_year'>;

/** Why the years and the epoch of a formation can't both be right, if they can't */
export function yearsWarning(formation: FormationPeriod): string | null {
  const { epoch, start_year, end_year } = formation;
  const years = yearRange(formation);
  if (!epoch || !years || epochMeetsYears(epoch, start_year, end_year)) return null;
  return m.formations_years_differ({ years, epoch });
}

/** Why a model of an epoch is not of the time of a formation, if it isn't */
export function epochWarning(
  epoch: string | null | undefined,
  formation: FormationPeriod
): string | null {
  // The years only tell when there is no epoch
  const period = formation.epoch || yearRange(formation);
  if (!epoch || !period) return null;
  const fits = formation.epoch
    ? epochsMeet(epoch, formation.epoch)
    : epochMeetsYears(epoch, formation.start_year, formation.end_year);
  return fits ? null : m.formations_epoch_differs({ epoch, period });
}
