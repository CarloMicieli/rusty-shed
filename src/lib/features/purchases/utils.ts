import * as m from '#lib/paraglide/messages.js';
import { PURCHASE_KINDS, type PurchaseKind } from '#lib/schemas/purchase-form.ts';

export function purchaseKindLabel(kind: PurchaseKind): string {
  switch (kind) {
    case 'RAILWAY_MODEL':
      return m.purchase_kind_model();
    case 'DECODER':
      return m.dcc_management_decoder_label();
    case 'PUBLICATION':
      return m.purchase_kind_publication();
    case 'TRACK':
      return m.purchase_kind_track();
    case 'SCENERY':
      return m.app_scenery();
    case 'SPARE_PART':
      return m.purchase_kind_spare_part();
  }
}

export function purchaseKindOptions(): { value: PurchaseKind; label: string }[] {
  return PURCHASE_KINDS.map((value) => ({ value, label: purchaseKindLabel(value) }));
}
