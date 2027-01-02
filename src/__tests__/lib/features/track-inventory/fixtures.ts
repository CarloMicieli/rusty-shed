import type { TrackInventoryItemView, TrackPurchaseView } from '#lib/bindings.ts';

export function makeTrackItem(
  id: string,
  quantity: number,
  required: number,
  description = `Straight ${id}`
): TrackInventoryItemView {
  return {
    track_id: `trn:track:${id}`,
    track_product: {
      track_id: `trn:track:${id}`,
      manufacturer_id: 'roco',
      manufacturer_name: 'Roco',
      product_code: id,
      description,
      details: null,
      details_language: null,
      track_type: 'STRAIGHT',
      track_code: 'CODE_83',
      with_roadbed: false,
      length: null,
      radius: null,
      scale: null,
      power_method: null
    },
    quantity,
    required
  };
}

export function makeTrackPurchase(
  id: string,
  date: string,
  amount: number,
  currency: TrackPurchaseView['price']['currency'] = 'EUR'
): TrackPurchaseView {
  return {
    id: `trn:track-purchase:${id}`,
    track_product: makeTrackItem(id, 1, 0).track_product,
    quantity: 4,
    price: { amount, currency },
    seller_id: 'trn:seller:model-shop',
    seller_name: 'Model Shop',
    purchase_date: date
  };
}
