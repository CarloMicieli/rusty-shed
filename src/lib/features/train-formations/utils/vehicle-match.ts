import type {
  FormationCandidateView,
  FormationElementView,
  MatchAspect,
  VehicleFactsView
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { prototypeName } from '#lib/utils/prototypes.ts';
import { getServiceLevelOptions, getSubcategoryOptions } from '#lib/utils/vehicle-options.ts';

/** What a place asks for: its prototype, or the family of it */
type Place = Pick<FormationElementView, 'prototype' | 'match_rule'>;

/** A vehicle compared with a place */
type Compared = Pick<FormationCandidateView, 'facts' | 'comparison'>;

/** The family that the place accepts as a whole, if it does */
export function acceptedFamily({ prototype, match_rule }: Place): string | null {
  return match_rule === 'FAMILY' ? (prototype.familyCode ?? null) : null;
}

function typeLabel({ category, rolling_stock_type }: VehicleFactsView): string {
  const options = getSubcategoryOptions(category);
  return (rolling_stock_type && options.find(({ id }) => id === rolling_stock_type)?.label) || '';
}

function classLabel({ service_level }: VehicleFactsView): string {
  return (
    (service_level && getServiceLevelOptions().find(({ id }) => id === service_level)?.label) || ''
  );
}

/** "Compartment coach · 2nd class" */
export function typeAndClass(facts: VehicleFactsView): string {
  return [typeLabel(facts), classLabel(facts)].filter(Boolean).join(' · ');
}

function factsOf({ prototype }: Place): VehicleFactsView {
  return {
    category: prototype.category,
    railway_company_name: prototype.railwayCompanyName,
    series_code: prototype.seriesCode,
    series_label: prototype.seriesLabel,
    rolling_stock_type: prototype.rollingStockType,
    service_level: prototype.serviceLevel
  };
}

/** The aspect, what the place expects of it, and what the vehicle has */
function aspectTexts(place: Place, facts: VehicleFactsView, aspect: MatchAspect) {
  const wanted = factsOf(place);
  switch (aspect) {
    case 'PROTOTYPE': {
      const isForeign = wanted.railway_company_name !== facts.railway_company_name;
      const name = (vehicle: VehicleFactsView) =>
        prototypeName({ seriesCode: vehicle.series_code, seriesLabel: vehicle.series_label });
      const withCompany = (text: string, vehicle: VehicleFactsView) =>
        isForeign ? `${text} · ${vehicle.railway_company_name}` : text;
      return {
        aspect: m.formations_match_prototype(),
        expected: withCompany(acceptedFamily(place) ?? name(wanted), wanted),
        actual: withCompany(name(facts), facts)
      };
    }
    case 'TYPE':
      return {
        aspect: m.rolling_stock_field_type(),
        expected: typeLabel(wanted),
        actual: typeLabel(facts)
      };
    case 'SERVICE_LEVEL':
      return {
        aspect: m.rolling_stock_field_service_level(),
        expected: classLabel(wanted),
        actual: classLabel(facts)
      };
  }
}

/** Why the vehicle is not surely the one of the place: what was expected, and what is there */
export function matchDetails(
  place: Place,
  { facts, comparison }: Compared,
  except?: MatchAspect
): string[] {
  const isSubstitute = comparison.outcome === 'SUBSTITUTE';
  const aspects = isSubstitute ? comparison.different : comparison.unknown;
  return aspects
    .filter((aspect) => aspect !== except)
    .map((aspect) => {
      const texts = aspectTexts(place, facts, aspect);
      return isSubstitute ? m.formations_match_different(texts) : m.formations_match_unknown(texts);
    });
}
