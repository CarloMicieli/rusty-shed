/**
 * Simplified Railway Model type for the RailwayModelCard component.
 * This is a flattened view optimized for display purposes.
 *
 * TODO: Map from RailwayModelView (bindings.ts) to this simplified structure
 */
import type { AvailabilityStatus, BodyShellType, ChassisType, Language } from '#lib/bindings.ts';

export interface RailwayModel {
  id: string;
  /** Null when only its name is known */
  manufacturer_id: string | null;
  manufacturer: string;
  product_code: string;
  scale: string;
  era: string | null;
  power_method: string | null;
  category: string | null;
  delivery_date: string | null;
  availability_status?: AvailabilityStatus | null;
  /** The length of the whole set, when its maker states it */
  total_length_mm?: number | null;
  description: string | null;
  descriptionLang: Language;
  details: string | null;
  detailsLang: Language | null;
  status: 'InCollection' | 'Wishlist';
  rolling_stock: RollingStock[];
}

export interface RollingStock {
  id: string;
  ownedRollingStockId: string;
  currentCouplerId: string | null;
  railway_model_id: number;
  /** Its logo is shown when it has one */
  railway_company_id?: string | null;
  railway_company: string | null;
  country_code: string | null;
  series_code: string;
  series_name: string | null;
  rolling_stock_type: string | null;
  category: string | null;
  subcategory: string | null;
  /** Passenger cars only */
  service_level?: string | null;
  friendly_name?: string | null;
  road_number: string | null;
  depot: string | null;
  livery: string | null;
  length_mm: number | null;
  control_type: string | null;
  dcc_interface: string | null;
  coupling_type: string | null;
  close_couplers: boolean | null;
  digital_shunting: boolean | null;
  minimum_radius_mm?: number | null;
  body_shell?: BodyShellType | null;
  chassis?: ChassisType | null;
  flywheel_fitted?: boolean | null;
  lights?: boolean | null;
  interior_lights?: boolean | null;
  sprung_buffers?: boolean | null;
  is_dummy?: boolean;
  /** Set on the owned vehicle only */
  dcc_address?: number | null;
  /** The decoder in it, when it is on record; it may have no address */
  installed_decoder_id?: string | null;
}
