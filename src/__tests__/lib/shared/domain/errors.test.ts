import { afterEach, describe, it, expect } from 'vitest';
import { locales, overwriteGetLocale } from '#lib/paraglide/runtime.js';
import {
  getErrorMessage,
  isValidationError,
  isNotFoundError,
  isRetryableError,
  type ErrorKind,
  type NormalizedError
} from '#lib/shared/domain/errors.ts';

describe('getErrorMessage', () => {
  const failure = (kind: ErrorKind, more: Partial<NormalizedError> = {}): NormalizedError => ({
    kind,
    message: 'from the backend',
    retryable: false,
    ...more
  });

  afterEach(() => overwriteGetLocale(() => 'en'));

  it.each([
    ['database', "The database can't be read or changed."],
    ['not_found', "The entry wasn't found."],
    ['permission_denied', "The app doesn't have the permission for this."],
    ['validation', "Some of the values aren't valid."],
    ['unknown', 'An unexpected error occurred.']
  ] as const)('explains %s without the text of the backend', (kind, text) => {
    expect(getErrorMessage(failure(kind))).toBe(text);
  });

  it.each(['database', 'not_found', 'permission_denied', 'validation', 'unknown'] as const)(
    'explains %s in each language',
    (kind) => {
      const texts = locales.map((locale) => {
        overwriteGetLocale(() => locale);
        return getErrorMessage(failure(kind));
      });
      expect(new Set(texts).size).toBe(locales.length);
      expect(texts).not.toContain('from the backend');
    }
  );

  it('explains the broken rules that it knows, once each', () => {
    const issue = (code: string) => ({ code, params: {} });
    const error = failure('validation', {
      fields: { purchase_date: 'error_date_in_future', sale_date: 'error_date_in_future' },
      issues: {
        purchase_date: [issue('error_date_in_future')],
        sale_date: [issue('error_date_in_future')],
        name: [issue('error_name_without_letters_or_digits'), issue('invalid')]
      }
    });
    expect(getErrorMessage(error)).toBe(
      'The date cannot be in the future · The name needs at least one letter or digit.'
    );
  });

  it('hides the fields and the rules that it does not know', () => {
    const error = failure('validation', {
      fields: { owner_id: 'must be a uuid' },
      issues: { owner_id: [{ code: 'invalid', params: {} }] }
    });
    expect(getErrorMessage(error)).toBe("Some of the values aren't valid.");
  });

  it.each(['business_rule', 'conflict', 'exchange_rate'] as const)(
    'keeps the specific text of %s',
    (kind) => {
      expect(getErrorMessage(failure(kind, { message: 'Already sold' }))).toBe('Already sold');
    }
  );
});

describe('isValidationError', () => {
  it('should return true for validation errors', () => {
    const error: NormalizedError = {
      kind: 'validation',
      message: 'Validation failed',
      retryable: false,
      fields: { name: 'Required' }
    };

    expect(isValidationError(error)).toBe(true);
  });

  it('should return false for non-validation errors', () => {
    const error: NormalizedError = {
      kind: 'database',
      message: 'Connection failed',
      retryable: true
    };

    expect(isValidationError(error)).toBe(false);
  });

  it('should narrow type when true', () => {
    const error: NormalizedError = {
      kind: 'validation',
      message: 'Validation failed',
      retryable: false,
      fields: { email: 'Invalid' }
    };

    if (isValidationError(error)) {
      // Type should be narrowed to include fields
      expect(error.fields.email).toBe('Invalid');
    }
  });
});

describe('isNotFoundError', () => {
  it('should return true for not_found errors', () => {
    const error: NormalizedError = {
      kind: 'not_found',
      message: 'Resource not found',
      retryable: false
    };

    expect(isNotFoundError(error)).toBe(true);
  });

  it('should return false for other error kinds', () => {
    const errors: NormalizedError[] = [
      { kind: 'database', message: 'DB error', retryable: true },
      { kind: 'validation', message: 'Validation error', retryable: false },
      { kind: 'permission_denied', message: 'Permission error', retryable: false },
      { kind: 'unknown', message: 'Unknown error', retryable: false }
    ];

    errors.forEach((error) => {
      expect(isNotFoundError(error)).toBe(false);
    });
  });
});

describe('isRetryableError', () => {
  it('should return true for database errors', () => {
    const error: NormalizedError = {
      kind: 'database',
      message: 'Connection timeout',
      retryable: true
    };

    expect(isRetryableError(error)).toBe(true);
  });

  it('should return false for unknown errors', () => {
    const error: NormalizedError = {
      kind: 'unknown',
      message: 'Something went wrong',
      retryable: false
    };

    expect(isRetryableError(error)).toBe(false);
  });

  it('should return false for non-retryable errors', () => {
    const errors: NormalizedError[] = [
      { kind: 'not_found', message: 'Not found', retryable: false },
      { kind: 'validation', message: 'Validation failed', fields: {}, retryable: false },
      { kind: 'permission_denied', message: 'Permission denied', retryable: false },
      { kind: 'business_rule', message: 'Seller in use', retryable: false },
      { kind: 'conflict', message: 'Already exists', retryable: false }
    ];

    errors.forEach((error) => {
      expect(isRetryableError(error)).toBe(false);
    });
  });
});
