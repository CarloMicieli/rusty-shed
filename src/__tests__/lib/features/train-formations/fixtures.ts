import type {
  FormationCandidateView,
  FormationCategoryView,
  FormationElementView,
  TrainFormationDetail,
  TrainFormationSummary
} from '#lib/bindings.ts';
import { makePrototype } from '../prototypes/fixtures';

export { makePrototype };

export const noDetails: FormationElementView['details'] = {
  service_level: null,
  livery_id: null,
  livery: null,
  road_number: null,
  note: null,
  evidence: null
};

export function makeCategory(
  overrides: Partial<FormationCategoryView> = {}
): FormationCategoryView {
  return {
    id: 'trn:formation-category:eurocity',
    name: 'EuroCity',
    is_custom: false,
    ...overrides
  };
}

export function makeElement(overrides: Partial<FormationElementView> = {}): FormationElementView {
  const prototype = makePrototype(overrides.prototype);

  return {
    id: 'trn:element:1',
    position_order: 0,
    prototype,
    owned_rolling_stock_id: null,
    snapshot_series_code: null,
    snapshot_company_name: null,
    stock_not_found: false,
    assigned_model: null,
    assigned_vehicle: null,
    traction_override: 0,
    match_rule: 'PROTOTYPE',
    details: noDetails,
    loads: [],
    loads_too_long: null,
    is_traction_slot: prototype.isMotorized && !prototype.defaultIsDummy,
    ...overrides
  };
}

/** A second class coach that is what the place asks for */
export function makeCandidate(
  id: string,
  comparison: Partial<FormationCandidateView['comparison']> = {},
  facts: Partial<FormationCandidateView['facts']> = {}
) {
  return {
    owned_rolling_stock_id: id,
    facts: {
      category: 'PASSENGER_CAR',
      railway_company_name: 'FS',
      series_code: 'UIC-X Tipo 1968',
      series_label: null,
      rolling_stock_type: 'COMPARTMENT_COACH',
      service_level: 'SECOND',
      livery: null,
      road_number: null,
      ...facts
    },
    comparison: {
      outcome: 'MEETS',
      closeness: 'PROTOTYPE',
      different: [],
      unknown: [],
      ...comparison
    }
  } satisfies FormationCandidateView;
}

export function makeDetail(overrides: Partial<TrainFormationDetail> = {}): TrainFormationDetail {
  return {
    id: 'trn:formation:1',
    name: 'Gottardo 1974',
    category: makeCategory(),
    start_year: 1974,
    end_year: 1982,
    epoch: 'IV',
    notes: 'Classic consist',
    route: { origin: null, destination: null, train_number: null },
    sources: [],
    elements: [makeElement()],
    has_traction: true,
    ...overrides
  };
}

export function makeSummary(overrides: Partial<TrainFormationSummary> = {}): TrainFormationSummary {
  return {
    id: 'trn:formation:1',
    name: 'Gottardo 1974',
    category: makeCategory(),
    start_year: null,
    end_year: null,
    epoch: 'IV',
    route: { origin: null, destination: null, train_number: null },
    element_count: 3,
    has_traction: true,
    owned_count: 2,
    planned_count: 1,
    ...overrides
  };
}
