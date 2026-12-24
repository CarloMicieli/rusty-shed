import type {
  RailwayModelView,
  CollectionItemView,
  RailwayModelImageResponse,
  RollingStockCategory,
  RollingStockView,
  OwnedRollingStockView,
  LengthOverBuffers,
  DeliveryDate
} from '$lib/bindings';

import type { RailwayModel, RollingStock } from '$lib/types/railway-model';

const ROLLING_STOCK_LABELS: Record<RollingStockCategory, string> = {
  LOCOMOTIVE: 'Locomotive',
  ELECTRIC_MULTIPLE_UNIT: 'Electric Multiple Unit',
  FREIGHT_CAR: 'Freight Car',
  PASSENGER_CAR: 'Passenger Car',
  RAILCAR: 'Railcar'
};

/** Stands for a vehicle that the model no longer has */
const UNKNOWN_ROLLING_STOCK: RollingStock = {
  id: '',
  ownedRollingStockId: '',
  currentCouplerId: null,
  railway_model_id: 0,
  railway_company: null,
  country_code: null,
  series_code: '',
  series_name: null,
  rolling_stock_type: null,
  category: null,
  subcategory: null,
  service_level: null,
  friendly_name: null,
  road_number: null,
  depot: null,
  livery: null,
  length_mm: null,
  control_type: null,
  dcc_interface: null,
  coupling_type: null,
  close_couplers: null,
  digital_shunting: null
};

/**
 * Transform RailwayModelView + CollectionItemView + Image to RailwayModel.
 *
 * This mapper combines data from multiple sources to create the simplified
 * RailwayModel interface expected by RailwayModelCard component.
 *
 * @param modelView - The railway model view from the backend
 * @param collectionItem - Optional collection item with owned rolling stock details
 * @param imageResponse - Optional image response with image path
 * @returns Simplified RailwayModel for display purposes
 */
export function toRailwayModel(
  modelView: RailwayModelView,
  collectionItem: CollectionItemView | null = null,
  imageResponse: RailwayModelImageResponse | null = null
): RailwayModel {
  // Determine if this is in collection or wishlist
  const status = collectionItem ? 'InCollection' : 'Wishlist';

  // Get image path from response
  const imagePath = imageResponse?.imagePath ?? null;

  // Transform rolling stock
  const rollingStock = collectionItem
    ? transformOwnedRollingStock(collectionItem.rollingStocks, modelView.rollingStock)
    : modelView.rollingStock.map(toRollingStock);

  return {
    id: modelView.id,
    manufacturer: modelView.manufacturer?.display ?? '—',
    product_code: modelView.productCode,
    scale: modelView.scale,
    era: modelView.epoch,
    power_method: modelView.powerMethod,
    category: modelView.category,
    delivery_date: formatDeliveryDate(modelView.deliveryDate),
    availability_status: modelView.availabilityStatus ?? null,
    total_length_mm: toNumber(modelView.totalLength),
    description: modelView.description,
    descriptionLang: modelView.descriptionLang,
    details: modelView.details ?? null,
    detailsLang: modelView.detailsLang ?? null,
    image_path: imagePath,
    status,
    rolling_stock: rollingStock
  };
}

/** What the backend knows of the vehicle itself, whoever owns it */
function toRollingStock(view: RollingStockView): RollingStock {
  const specs = view.technicalSpecifications;
  const coupling = specs?.coupling;
  return {
    id: view.id,
    ownedRollingStockId: '',
    currentCouplerId: null,
    railway_model_id: 0, // Not available from view
    railway_company: view.railway.display,
    country_code: view.railway.countryCode ?? null,
    series_code: view.seriesCode,
    series_name: view.series ?? null,
    rolling_stock_type: ROLLING_STOCK_LABELS[view.category],
    category: view.category,
    subcategory: view.rollingStockType ?? null,
    service_level: view.serviceLevel ?? null,
    friendly_name: view.friendlyName ?? null,
    road_number: view.roadNumber ?? null,
    depot: view.depot ?? null,
    livery: view.livery ?? null,
    length_mm: extractMm(view.lengthOverBuffer),
    control_type: view.control ?? null,
    dcc_interface: view.dccInterface ?? null,
    coupling_type: coupling?.socket ?? null,
    close_couplers: flagToBool(coupling?.close_couplers),
    digital_shunting: flagToBool(coupling?.digital_shunting),
    minimum_radius_mm: toNumber(specs?.minimum_radius),
    body_shell: specs?.body_shell ?? null,
    chassis: specs?.chassis ?? null,
    flywheel_fitted: flagToBool(specs?.flywheel_fitted),
    lights: flagToBool(specs?.lights),
    interior_lights: flagToBool(specs?.interior_lights),
    sprung_buffers: flagToBool(specs?.sprung_buffers),
    is_dummy: view.isDummy
  };
}

/** Combines the vehicles of the user with what the backend knows of each */
function transformOwnedRollingStock(
  ownedViews: OwnedRollingStockView[],
  rollingStockViews: RollingStockView[]
): RollingStock[] {
  return ownedViews.map((owned) => {
    // Match against the catalog rolling stock ID (rollingStockId), not the
    // collecting-domain owned rolling stock ID (id) — these are different types.
    const view = rollingStockViews.find(({ id }) => id === owned.rollingStockId);
    return {
      ...(view ? toRollingStock(view) : UNKNOWN_ROLLING_STOCK),
      // Use the catalog rolling stock ID so the backend update command can
      // locate the unit within the railway model aggregate.
      id: owned.rollingStockId,
      ownedRollingStockId: owned.id,
      currentCouplerId: owned.currentCouplerId ?? null,
      country_code: owned.countryCode ?? null,
      road_number: owned.roadNumber ?? null,
      control_type: owned.control ?? null,
      dcc_interface: owned.digital?.interface ?? owned.dccInterface ?? null,
      dcc_address: owned.digital?.dcc_address ?? null
    };
  });
}

function flagToBool(flag: string | null | undefined): boolean | null {
  if (flag === 'YES') return true;
  if (flag === 'NO') return false;
  return null;
}

/** Decimals are typed as strings, but the backend sends numbers */
function toNumber(value: unknown): number | null {
  return value === null || value === undefined ? null : Number(value);
}

/**
 * Extract millimeter length from a LengthOverBuffers value.
 */
function extractMm(len: LengthOverBuffers | null | undefined): number | null {
  const mm = len?.millimeters;
  if (!mm) return null;
  // Runtime: Rust's custom serde serializes Length as a number/string directly
  if (typeof mm === 'number') return mm;
  if (typeof mm === 'string') return Number(mm);
  // Fallback: handle tagged union format (for type safety)
  if (typeof mm === 'object' && 'Millimeters' in mm) {
    return Number((mm as Record<string, unknown>).Millimeters);
  }
  return null;
}

/**
 * Format a DeliveryDate value to a human-readable string.
 *
 * At runtime, Rust serialises DeliveryDate as a plain string via Display
 * (e.g. "2026", "2026/01", "2026/Q3"), so the fast-path handles that.
 * The tagged-union branches are kept for type completeness.
 */
function formatDeliveryDate(d: DeliveryDate | null | undefined): string | null {
  if (!d) return null;
  // Runtime fast-path: Rust serialises DeliveryDate as a Display string.
  if (typeof d === 'string') return d;
  if ('Year' in d) return String(d.Year);
  if ('YearMonth' in d && d.YearMonth)
    return `${d.YearMonth.year}/${String(d.YearMonth.month).padStart(2, '0')}`;
  if ('YearQuarter' in d && d.YearQuarter) return `${d.YearQuarter.year}/${d.YearQuarter.quarter}`;
  return null;
}
