/**
 * Compatibility exports for the canonical shared error types and helpers.
 *
 * New code should import these from $lib/shared/domain.
 */
export type { ErrorKind, NormalizedError, SafeResult } from '../shared/domain/errors';
export {
  getErrorMessage,
  getToastMessage,
  isValidationError,
  isNotFoundError,
  isDatabaseError,
  isRetryableError
} from '../shared/domain/errors';
