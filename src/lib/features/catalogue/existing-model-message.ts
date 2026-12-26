import type { AddRailwayModelResult, RailwayModelDetail } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

const DETAIL_LABELS: Record<RailwayModelDetail, () => string> = {
  description: () => m.railway_model_field_description(),
  details: () => m.railway_model_field_details(),
  deliveryDate: () => m.railway_model_field_delivery_date(),
  availabilityStatus: () => m.form_new_model_availability_status(),
  rollingStocks: () => m.add_model_section_rolling_stock()
};

/** Tells what was filled in, and what was not saved, after adding a model the catalogue had */
export function existingModelMessage(
  code: string,
  { filledDetails }: Pick<AddRailwayModelResult, 'filledDetails'>
): string {
  if (filledDetails.length === 0) return m.add_model_already_exists({ code });

  const details = filledDetails.map((detail) => DETAIL_LABELS[detail]()).join(', ');
  return m.add_model_missing_details_filled({ code, details });
}
