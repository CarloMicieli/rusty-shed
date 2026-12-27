/**
 * Normalized error types for the application.
 *
 * These types provide a consistent error interface across the application,
 * abstracting away the underlying Rust CommandError structure.
 */

import type { RefusalReason } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

/**
 * Error kinds that map to Rust CommandError variants.
 */
export type ErrorKind =
  | 'database'
  | 'not_found'
  | 'validation'
  | 'permission_denied'
  | 'business_rule'
  | 'conflict'
  | 'exchange_rate'
  | 'unknown';

/** A rule of the backend that a value breaks, for a message that needs more than its text */
export interface ValidationIssue {
  code: string;
  /** What the rule was checked against, such as how many pieces are missing */
  params: Record<string, unknown>;
}

/**
 * Normalized error structure used throughout the application.
 *
 * This provides a consistent interface for error handling across all UI components,
 * regardless of the underlying error source (Rust IPC, JavaScript, etc.).
 */
export interface NormalizedError {
  /**
   * The category of error that occurred.
   */
  kind: ErrorKind;

  /**
   * Human-readable error message. For a refusal with a reason, in the language of the user.
   */
  message: string;

  /**
   * Why the backend refused the change.
   * Only populated for the kinds `business_rule` and `conflict`.
   */
  reason?: RefusalReason;

  /**
   * Whether this error is retryable.
   */
  retryable: boolean;

  /**
   * Backend error identifier for log correlation.
   * Optional only for legacy or client-only JavaScript errors.
   */
  errorId?: string;

  /**
   * Field-specific validation errors.
   * Only populated for validation errors.
   * Key is the field name, value is the error message for that field.
   */
  fields?: Record<string, string>;

  /**
   * The broken rules by field, when the backend tells their code.
   * Only populated for validation errors.
   */
  issues?: Record<string, ValidationIssue[]>;
}

/**
 * Result type for operations that can fail with a normalized error.
 */
export type SafeResult<T> = { ok: true; data: T } | { ok: false; error: NormalizedError };

/**
 * Extract a user-friendly error message from a NormalizedError.
 *
 * For validation errors with multiple fields, creates a summary message.
 *
 * @param error - The normalized error to extract a message from
 * @returns A human-readable error message
 */
export function getErrorMessage(error: NormalizedError): string {
  if (error.kind === 'validation' && error.fields && Object.keys(error.fields).length > 0) {
    const fieldErrors = Object.entries(error.fields)
      .map(([field, msg]) => `${field}: ${msg}`)
      .join(', ');
    return `${error.message} (${fieldErrors})`;
  }
  // Its text is for the log
  if (error.reason?.code === 'OTHER') return m.refusal_other();
  return error.message;
}

/**
 * Get a shortened error message suitable for toast notifications.
 *
 * @param error - The normalized error
 * @returns A concise error message
 */
export function getToastMessage(error: NormalizedError): string {
  switch (error.kind) {
    case 'not_found':
      return m.error_toast_not_found();
    case 'validation':
      return m.error_toast_validation();
    case 'permission_denied':
      return m.error_toast_permission_denied();
    case 'database':
      return m.error_toast_database();
    case 'business_rule':
    case 'conflict':
      return getErrorMessage(error);
    case 'exchange_rate':
      // Already in the language of the user
      return error.message;
    case 'unknown':
    default:
      return m.error_toast_unknown();
  }
}

/**
 * Check if an error is a validation error.
 */
export function isValidationError(error: NormalizedError): error is NormalizedError & {
  kind: 'validation';
  fields: Record<string, string>;
} {
  return error.kind === 'validation';
}

/**
 * Check if an error is a not found error.
 */
export function isNotFoundError(error: NormalizedError): boolean {
  return error.kind === 'not_found';
}

/**
 * Check if an error is a database error.
 */
export function isDatabaseError(error: NormalizedError): boolean {
  return error.kind === 'database';
}

/**
 * Check if an error is retryable.
 */
export function isRetryableError(error: NormalizedError): boolean {
  return error.retryable;
}
