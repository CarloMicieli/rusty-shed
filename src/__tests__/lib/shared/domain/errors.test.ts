import { describe, it, expect } from 'vitest';
import {
  getErrorMessage,
  getToastMessage,
  isValidationError,
  isNotFoundError,
  isRetryableError,
  type NormalizedError
} from '#lib/shared/domain/errors.ts';

describe('getErrorMessage', () => {
  it('should return message for non-validation errors', () => {
    const error: NormalizedError = {
      kind: 'database',
      message: 'Connection failed',
      retryable: true
    };

    expect(getErrorMessage(error)).toBe('Connection failed');
  });

  it('should combine message and fields for validation errors', () => {
    const error: NormalizedError = {
      kind: 'validation',
      message: 'Validation failed',
      retryable: false,
      fields: {
        name: 'Name is required',
        email: 'Invalid email'
      }
    };

    const result = getErrorMessage(error);
    expect(result).toContain('Validation failed');
    expect(result).toContain('name: Name is required');
    expect(result).toContain('email: Invalid email');
  });

  it('should handle validation errors with empty fields', () => {
    const error: NormalizedError = {
      kind: 'validation',
      message: 'Validation failed',
      retryable: false,
      fields: {}
    };

    expect(getErrorMessage(error)).toBe('Validation failed');
  });

  it('should handle validation errors without fields property', () => {
    const error: NormalizedError = {
      kind: 'validation',
      message: 'Validation failed',
      retryable: false
    };

    expect(getErrorMessage(error)).toBe('Validation failed');
  });
});

describe('getToastMessage', () => {
  it('should return short message for not_found', () => {
    const error: NormalizedError = {
      kind: 'not_found',
      message: 'Item with id 123 not found',
      retryable: false
    };

    expect(getToastMessage(error)).toBe('Resource not found');
  });

  it('should return short message for validation', () => {
    const error: NormalizedError = {
      kind: 'validation',
      message: 'Multiple fields failed validation',
      retryable: false,
      fields: { name: 'Required' }
    };

    expect(getToastMessage(error)).toBe('Validation failed');
  });

  it('should return short message for permission_denied', () => {
    const error: NormalizedError = {
      kind: 'permission_denied',
      message: 'You do not have permission to delete this resource',
      retryable: false
    };

    expect(getToastMessage(error)).toBe('Permission denied');
  });

  it('should return short message for database', () => {
    const error: NormalizedError = {
      kind: 'database',
      message: 'SQLSTATE[HY000]: General error: 1 disk I/O error',
      retryable: true
    };

    expect(getToastMessage(error)).toBe('Database error occurred');
  });

  it.each(['business_rule', 'conflict'] as const)(
    'should return the backend message for %s',
    (kind) => {
      const error: NormalizedError = { kind, message: 'Already exists', retryable: false };

      expect(getToastMessage(error)).toBe('Already exists');
    }
  );

  it('should return short message for unknown', () => {
    const error: NormalizedError = {
      kind: 'unknown',
      message: 'Something unexpected happened',
      retryable: false
    };

    expect(getToastMessage(error)).toBe('An unexpected error occurred');
  });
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
