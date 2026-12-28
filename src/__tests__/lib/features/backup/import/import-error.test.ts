import { describe, expect, it } from 'vitest';
import { importErrorMessage } from '#lib/features/backup/import/utils/import-error.ts';
import { normalizeError } from '#lib/shared/services/index.ts';
import * as m from '#lib/paraglide/messages.js';

describe('importErrorMessage', () => {
  it.each([
    [
      { NotFound: { message: 'manifest.json', error_id: 'e-1' } },
      m['import.error.manifestMissing']()
    ],
    [{ DatabaseError: { message: 'locked', error_id: 'e-2' } }, m['import.error.importFailed']()],
    [{ Unknown: { message: 'record 12', error_id: 'e-3' } }, m['import.error.analyzeFailed']()],
    [
      { ValidationError: { fields: { version: [{ code: 'x' }] }, error_id: 'e-4' } },
      m.import_error_unsupported_version()
    ],
    [
      { ValidationError: { fields: { path: [{ code: 'x' }] }, error_id: 'e-5' } },
      m['import.error.analyzeFailed']()
    ],
    [
      {
        BusinessRule: {
          reason: { code: 'UNSUPPORTED_VERSION' },
          message: 'from the backend',
          error_id: 'e-6'
        }
      },
      `${m['import.error.analyzeFailed']()} (${m.refusal_unsupported_version()})`
    ],
    [
      { BusinessRule: { reason: { code: 'OTHER' }, message: 'from the backend', error_id: 'e-7' } },
      m['import.error.analyzeFailed']()
    ],
    [new Error('Network error'), m['import.error.analyzeFailed']()]
  ])('tells what is wrong with the archive: %o', (error, message) => {
    expect(importErrorMessage(normalizeError(error))).toBe(message);
  });
});
