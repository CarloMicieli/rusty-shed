import type { RefusalReason } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

/** Explains a refusal, or gives `null` when only the text of the backend tells the reason */
export function refusalMessage(reason: RefusalReason): string | null {
  switch (reason.code) {
    case 'PROTECTED':
      return m.refusal_protected();
    case 'IN_USE':
      return m.refusal_in_use();
    case 'NAME_LOCKED':
      return m.refusal_name_locked();
    case 'DUPLICATE_NAME':
      return m.refusal_duplicate_name();
    case 'DUPLICATE_CODE':
      return m.refusal_duplicate_code();
    case 'ALREADY_EXISTS':
      return m.refusal_already_exists();
    case 'SHARED_PRODUCT':
      return m.refusal_shared_product({ product: reason.product });
    case 'FOREIGN_LIVERY':
      return m.refusal_foreign_livery();
    case 'PROTOTYPE_LOCKED':
      return m.refusal_prototype_locked();
    case 'ADDRESS_IN_USE':
      return m.refusal_address_in_use();
    case 'OUT_OF_STOCK':
      return m.refusal_out_of_stock();
    case 'DECODERS_INSTALLED':
      return m.refusal_decoders_installed({ units: reason.units });
    case 'DECODER_MISMATCH':
      return m.refusal_decoder_mismatch({ decoder: reason.decoder, socket: reason.socket });
    case 'CURRENCY_LOCKED':
      return m.refusal_currency_locked();
    case 'DEPOSIT_TOO_HIGH':
      return m.refusal_deposit_too_high();
    case 'ALREADY_SOLD':
      return m.refusal_already_sold();
    case 'PURCHASE_RECORDED':
      return m.refusal_purchase_recorded();
    case 'ITEM_NOT_WANTED':
      return m.refusal_item_not_wanted();
    case 'MODIFIED_ELSEWHERE':
      return m.refusal_modified_elsewhere();
    case 'INVALID_YEARS':
      return m.refusal_invalid_years();
    case 'INCOMPATIBLE_VEHICLE':
      return m.refusal_incompatible_vehicle();
    case 'VEHICLE_IN_FORMATION':
      return m.refusal_vehicle_in_formation();
    case 'INVALID_IMAGE':
      return m.refusal_invalid_image();
    case 'UNSUPPORTED_VERSION':
      return m.refusal_unsupported_version();
    case 'INVALID_PACKAGE':
      return m.refusal_invalid_package({ detail: reason.detail });
    case 'NOT_CONNECTED':
      return m.refusal_not_connected();
    case 'OFFLINE':
      return m.refusal_offline();
    case 'SIGN_IN_CANCELLED':
      return m.refusal_sign_in_cancelled();
    case 'SIGN_IN_TIMEOUT':
      return m.refusal_sign_in_timeout();
    case 'SIGN_IN_EXPIRED':
      return m.refusal_sign_in_expired();
    case 'IMPORT_IN_PROGRESS':
      return m.refusal_import_in_progress();
    case 'DAMAGED_BACKUP':
      return m.refusal_damaged_backup();
    case 'NOT_SUPPORTED':
      return m.refusal_not_supported();
    case 'OTHER':
      return null;
  }
}
