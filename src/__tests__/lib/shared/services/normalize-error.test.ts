import { describe, expect, it } from 'vitest';
import { normalizeError } from '#lib/shared/services/TauriAdapter.ts';

describe('normalizeError', () => {
  it('handles object-style DatabaseError with fallback message and error id', () => {
    expect(
      normalizeError({
        DatabaseError: { message: 'db down', error_id: 'err-1' }
      })
    ).toEqual({ kind: 'database', message: 'db down', errorId: 'err-1', retryable: true });

    expect(
      normalizeError({
        DatabaseError: { foo: 'bar' }
      })
    ).toEqual({
      kind: 'database',
      message: 'Database error occurred',
      errorId: undefined,
      retryable: true
    });
  });

  it('handles object-style NotFound and PermissionDenied variants', () => {
    expect(
      normalizeError({
        NotFound: { message: 'missing', error_id: 'nf-1' }
      })
    ).toEqual({
      kind: 'not_found',
      message: 'missing',
      errorId: 'nf-1',
      retryable: false
    });

    expect(
      normalizeError({
        PermissionDenied: { message: 'denied', error_id: 'pd-1' }
      })
    ).toEqual({
      kind: 'permission_denied',
      message: 'denied',
      errorId: 'pd-1',
      retryable: false
    });
  });

  it('uses fallback messages for partial NotFound and PermissionDenied objects', () => {
    expect(normalizeError({ NotFound: {} })).toEqual({
      kind: 'not_found',
      message: 'Resource not found',
      errorId: undefined,
      retryable: false
    });
    expect(normalizeError({ PermissionDenied: {} })).toEqual({
      kind: 'permission_denied',
      message: 'Permission denied',
      errorId: undefined,
      retryable: false
    });
  });

  it('normalizes ValidationError field arrays/objects/string values', () => {
    const normalized = normalizeError({
      ValidationError: {
        fields: {
          name: [{ message: 'required' }],
          code: [{ code: 'invalid_format' }],
          email: 'invalid',
          misc: [null]
        },
        error_id: 'val-1'
      }
    });

    expect(normalized).toEqual({
      kind: 'validation',
      message: 'Validation failed',
      errorId: 'val-1',
      retryable: false,
      fields: {
        name: 'required',
        code: 'invalid_format',
        email: 'invalid',
        misc: 'Invalid value'
      },
      issues: { code: [{ code: 'invalid_format', params: {} }] }
    });
  });

  it('handles Unknown, BusinessRule and Conflict object/string forms', () => {
    expect(normalizeError({ Unknown: { message: 'u', error_id: 'u-1' } })).toEqual({
      kind: 'unknown',
      message: 'u',
      errorId: 'u-1',
      retryable: false
    });
    expect(normalizeError({ Unknown: 'plain unknown' })).toEqual({
      kind: 'unknown',
      message: 'plain unknown',
      retryable: false
    });
    expect(normalizeError({ BusinessRule: { message: 'rule', error_id: 'b-1' } })).toEqual({
      kind: 'business_rule',
      message: 'rule',
      errorId: 'b-1',
      retryable: false
    });
    expect(normalizeError({ Conflict: 'already exists' })).toEqual({
      kind: 'conflict',
      message: 'already exists',
      retryable: false
    });
    expect(normalizeError({ Conflict: { message: 'clash', error_id: 'c-1' } })).toEqual({
      kind: 'conflict',
      message: 'clash',
      errorId: 'c-1',
      retryable: false
    });
  });

  it('uses fallback messages for partial Unknown/BusinessRule/Conflict objects', () => {
    expect(normalizeError({ Unknown: {} })).toEqual({
      kind: 'unknown',
      message: 'An unexpected error occurred',
      retryable: false
    });
    expect(normalizeError({ BusinessRule: {} })).toEqual({
      kind: 'business_rule',
      message: 'Business rule violation',
      retryable: false
    });
    expect(normalizeError({ Conflict: {} })).toEqual({
      kind: 'conflict',
      message: 'Data conflict',
      retryable: false
    });
  });

  it('handles validation payload when fields are missing or non-record', () => {
    expect(normalizeError({ ValidationError: { error_id: 'v-2' } })).toEqual({
      kind: 'validation',
      message: 'Validation failed',
      errorId: 'v-2',
      fields: { error_id: 'v-2' },
      retryable: false
    });
    expect(normalizeError({ ValidationError: 'bad-format' as unknown })).toEqual({
      kind: 'unknown',
      message: '[object Object]',
      retryable: false
    });
  });

  it('normalizes direct field object values and non-object values', () => {
    const normalized = normalizeError({
      ValidationError: {
        fields: {
          a: { message: 'm' },
          b: { code: 'c' },
          c: 42
        }
      }
    });

    expect(normalized).toEqual({
      kind: 'validation',
      message: 'Validation failed',
      retryable: false,
      errorId: undefined,
      fields: {
        a: 'm',
        b: 'c',
        c: 'Invalid value'
      },
      issues: { b: [{ code: 'c', params: {} }] }
    });
  });

  it('handles empty javascript Error message with fallback text', () => {
    expect(normalizeError(new Error(''))).toEqual({
      kind: 'unknown',
      message: 'An unexpected error occurred',
      retryable: false
    });
  });
});
