import { describe, it, expect, vi, beforeEach } from 'vitest';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn()
}));

import { invoke } from '@tauri-apps/api/core';
import {
  safeInvoke,
  invokeOrThrow,
  safeInvokeWithRetry,
  normalizeError
} from '#lib/shared/services/TauriAdapter.ts';
import type { CommandError_Serialize, RefusalReason } from '#lib/bindings.ts';
import {
  getErrorMessage,
  getToastMessage,
  type NormalizedError
} from '#lib/shared/domain/errors.ts';

const mockInvoke = vi.mocked(invoke);

// ─── tests ────────────────────────────────────────────────────────────────

describe('normalizeError with exchange rates', () => {
  it.each([
    ['UNREACHABLE', /Check your connection/],
    ['NO_RATE', /no exchange rate for this currency/],
    ['INVALID_RESPONSE', /not valid/]
  ])('explains %s', (reason, message) => {
    const error = normalizeError({
      ExchangeRateUnavailable: { reason, message: 'internal', error_id: 'ERR-1' }
    });
    expect(error).toMatchObject({ kind: 'exchange_rate', errorId: 'ERR-1' });
    expect(error.message).toMatch(message);
  });
});

/** Name of every variant of the generated error, so that a new one needs a case here */
type Variant = CommandError_Serialize extends infer Error
  ? Error extends unknown
    ? {
        [Key in keyof Error]-?: Exclude<Error[Key], undefined> extends never ? never : Key;
      }[keyof Error]
    : never
  : never;

const detail = { message: 'from the backend', error_id: 'ERR-1' };

const contract: Record<Variant, [CommandError_Serialize, Partial<NormalizedError>]> = {
  DatabaseError: [
    { DatabaseError: detail },
    { kind: 'database', message: 'from the backend', retryable: true }
  ],
  NotFound: [
    { NotFound: detail },
    { kind: 'not_found', message: 'from the backend', retryable: false }
  ],
  ValidationError: [
    {
      ValidationError: {
        fields: { name: [{ code: 'required', message: 'Name is required', params: {} }] },
        error_id: 'ERR-1'
      }
    },
    { kind: 'validation', fields: { name: 'Name is required' }, retryable: false }
  ],
  PermissionDenied: [
    { PermissionDenied: detail },
    { kind: 'permission_denied', message: 'from the backend', retryable: false }
  ],
  Unknown: [
    { Unknown: detail },
    { kind: 'unknown', message: 'from the backend', retryable: false }
  ],
  BusinessRule: [
    { BusinessRule: { ...detail, reason: { code: 'OTHER' } } },
    { kind: 'business_rule', message: 'from the backend', retryable: false }
  ],
  Conflict: [
    { Conflict: { ...detail, reason: { code: 'OUT_OF_STOCK' } } },
    { kind: 'conflict', reason: { code: 'OUT_OF_STOCK' }, retryable: false }
  ],
  ExchangeRateUnavailable: [
    { ExchangeRateUnavailable: { ...detail, reason: 'NO_RATE' } },
    { kind: 'exchange_rate', retryable: false }
  ]
};

describe('normalizeError contract with CommandError', () => {
  it.each(Object.entries(contract))('should normalize %s', (_variant, [raw, expected]) => {
    expect(normalizeError(raw)).toMatchObject({ ...expected, errorId: 'ERR-1' });
  });
});

describe('normalizeError with refusals', () => {
  const refusal = (reason: RefusalReason) =>
    normalizeError({ Conflict: { reason, message: 'from the backend', error_id: 'ERR-1' } });

  it('explains the reason in the language of the user, with its details', () => {
    const error = refusal({ code: 'SHARED_PRODUCT', product: '4711' });
    expect(error.message).toMatch(/Both manufacturers have the product “4711”/);
    expect(getErrorMessage(error)).toBe(error.message);
    expect(getToastMessage(error)).toBe(error.message);
  });

  it('keeps the text of an internal refusal for the log, and shows a general one', () => {
    const error = refusal({ code: 'OTHER' });
    expect(error.message).toBe('from the backend');
    expect(getErrorMessage(error)).toBe("This change isn't possible.");
    expect(getToastMessage(error)).toBe("This change isn't possible.");
  });

  it('shows the text of the cloud backup, which has no reasons yet', () => {
    expect(getToastMessage(refusal({ code: 'CLOUD_BACKUP' }))).toBe('from the backend');
  });

  it('shows the text of the backend for a reason it does not know', () => {
    const error = normalizeError({
      BusinessRule: { reason: { code: 'NEW' }, message: 'from the backend', error_id: 'ERR-1' }
    });
    expect(getErrorMessage(error)).toBe('from the backend');
  });
});

describe('TauriAdapter', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('safeInvoke', () => {
    it('returns ok:true with data on success', async () => {
      const data = { id: 'w1', name: 'Default' };
      mockInvoke.mockResolvedValueOnce(data);

      const result = await safeInvoke<typeof data>('get_wishlists');

      expect(result.ok).toBe(true);
      if (result.ok) {
        expect(result.data).toEqual(data);
      }
    });

    it('passes command and args to invoke', async () => {
      mockInvoke.mockResolvedValueOnce(null);

      await safeInvoke('get_wishlist_by_id', { id: '123' });

      expect(mockInvoke).toHaveBeenCalledWith('get_wishlist_by_id', { id: '123' });
    });

    it('passes empty args when args not provided', async () => {
      mockInvoke.mockResolvedValueOnce(null);

      await safeInvoke('get_collection');

      expect(mockInvoke).toHaveBeenCalledWith('get_collection', {});
    });

    it('normalizes DatabaseError', async () => {
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'Constraint violated' });

      const result = await safeInvoke('some_command');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('database');
        expect(result.error.message).toBe('Constraint violated');
        expect(result.error.retryable).toBe(true);
      }
    });

    it('normalizes NotFound error', async () => {
      mockInvoke.mockRejectedValueOnce({ NotFound: 'Item not found' });

      const result = await safeInvoke('get_item');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('not_found');
        expect(result.error.message).toBe('Item not found');
        expect(result.error.retryable).toBe(false);
      }
    });

    it('normalizes ValidationError with structured fields', async () => {
      mockInvoke.mockRejectedValueOnce({
        ValidationError: {
          name: [
            {
              code: 'required',
              message: 'Name is required',
              params: {}
            }
          ],
          amount: [
            {
              code: 'invalid',
              message: null,
              params: {}
            }
          ],
          _general: [{ code: 'error_budget_state_invalid', message: null, params: {} }]
        }
      });

      const result = await safeInvoke('create_item');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('validation');
        expect(result.error.fields).toEqual({
          name: 'Name is required',
          amount: 'invalid',
          _general: 'error_budget_state_invalid'
        });
        expect(result.error.retryable).toBe(false);
      }
    });

    it('normalizes PermissionDenied error', async () => {
      mockInvoke.mockRejectedValueOnce({ PermissionDenied: 'Access denied' });

      const result = await safeInvoke('restricted_cmd');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('permission_denied');
        expect(result.error.retryable).toBe(false);
      }
    });

    it('normalizes Unknown error string', async () => {
      mockInvoke.mockRejectedValueOnce({ Unknown: 'Something went wrong' });

      const result = await safeInvoke('cmd');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('unknown');
        expect(result.error.message).toBe('Something went wrong');
        expect(result.error.retryable).toBe(false);
      }
    });

    it('normalizes Unknown error object', async () => {
      mockInvoke.mockRejectedValueOnce({
        Unknown: {
          message: 'Internal failure',
          error_id: 'ERR-1234-A'
        }
      });

      const result = await safeInvoke('cmd');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('unknown');
        expect(result.error.message).toBe('Internal failure');
        expect(result.error.errorId).toBe('ERR-1234-A');
        expect(result.error.retryable).toBe(false);
      }
    });

    it('normalizes JavaScript Error objects', async () => {
      mockInvoke.mockRejectedValueOnce(new Error('JS error'));

      const result = await safeInvoke('cmd');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('unknown');
        expect(result.error.message).toBe('JS error');
      }
    });

    it('normalizes unknown primitives', async () => {
      mockInvoke.mockRejectedValueOnce('plain string error');

      const result = await safeInvoke('cmd');

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('unknown');
      }
    });
  });

  describe('invokeOrThrow', () => {
    it('returns data on success', async () => {
      const data = [{ id: 'item1' }];
      mockInvoke.mockResolvedValueOnce(data);

      const result = await invokeOrThrow('list_items');
      expect(result).toEqual(data);
    });

    it('throws NormalizedError on failure', async () => {
      mockInvoke.mockRejectedValueOnce({ NotFound: 'Entity not found' });

      await expect(invokeOrThrow('get_item')).rejects.toMatchObject({
        kind: 'not_found',
        message: 'Entity not found'
      });
    });
  });

  describe('safeInvokeWithRetry', () => {
    it('returns immediately on success without retrying', async () => {
      const data = { id: '1' };
      mockInvoke.mockResolvedValueOnce(data);

      const result = await safeInvokeWithRetry('cmd', {}, 3);

      expect(result.ok).toBe(true);
      expect(mockInvoke).toHaveBeenCalledTimes(1);
    });

    it('does not retry non-retryable errors', async () => {
      mockInvoke.mockRejectedValue({ NotFound: 'Not found' }); // NotFound is retryable=false

      const result = await safeInvokeWithRetry('cmd', {}, 3, 0);

      expect(result.ok).toBe(false);
      expect(mockInvoke).toHaveBeenCalledTimes(1); // No retry
    });

    it('retries on retryable DatabaseError', async () => {
      // First 2 fail, 3rd succeeds
      mockInvoke
        .mockRejectedValueOnce({ DatabaseError: 'busy' })
        .mockRejectedValueOnce({ DatabaseError: 'busy' })
        .mockResolvedValueOnce({ id: '1' });

      const result = await safeInvokeWithRetry('cmd', {}, 3, 0);

      expect(result.ok).toBe(true);
      expect(mockInvoke).toHaveBeenCalledTimes(3);
    });

    it('returns last error after exhausting retries', async () => {
      mockInvoke.mockRejectedValue({ DatabaseError: 'persistent error' });

      const result = await safeInvokeWithRetry('cmd', {}, 2, 0);

      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.kind).toBe('database');
      }
      expect(mockInvoke).toHaveBeenCalledTimes(3); // 1 initial + 2 retries
    });
  });
});
