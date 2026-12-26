import * as m from '#lib/paraglide/messages.js';

/** Every error of the backend, with what the services make of it */
export const commandErrors = [
  [{ DatabaseError: { message: 'locked', error_id: 'e-1' } }, 'database', 'locked'],
  [{ NotFound: { message: 'gone', error_id: 'e-2' } }, 'not_found', 'gone'],
  [{ PermissionDenied: { message: 'no', error_id: 'e-3' } }, 'permission_denied', 'no'],
  [{ BusinessRule: { message: 'in use', error_id: 'e-4' } }, 'business_rule', 'in use'],
  [{ Conflict: { message: 'taken', error_id: 'e-5' } }, 'conflict', 'taken'],
  [{ Unknown: { message: 'odd', error_id: 'e-6' } }, 'unknown', 'odd'],
  [{ ValidationError: { fields: {}, error_id: 'e-7' } }, 'validation', 'Validation failed'],
  [
    { ExchangeRateUnavailable: { reason: 'NO_RATE', message: '-', error_id: 'e-8' } },
    'exchange_rate',
    m.error_exchange_rate_missing()
  ]
] as const;
