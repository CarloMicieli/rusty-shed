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
   * For the log. Only a refusal with a reason and an exchange rate have it in the language of the
   * user, who reads the text of `getErrorMessage`.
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

/** The broken rules that have a text of their own; the others are for the log */
const VALIDATION_MESSAGES: Record<string, () => string> = {
  error_name_without_letters_or_digits: () => m.quick_add_name_symbols_only(),
  error_date_in_future: () => m.purchase_validation_future_date(),
  unknown_country: () => m.quick_add_country_unknown()
};

function validationMessage(issues: ValidationIssue[]): string {
  const messages = issues.flatMap(({ code }) => VALIDATION_MESSAGES[code]?.() ?? []);
  return [...new Set(messages)].join(' · ') || m.error_toast_validation();
}

/**
 * Explains an error in the language of the user. The technical text of the backend is only for the
 * log, except for a refusal without a reason that the app knows.
 */
export function getErrorMessage(error: NormalizedError): string {
  switch (error.kind) {
    case 'not_found':
      return m.error_toast_not_found();
    case 'validation':
      return validationMessage(Object.values(error.issues ?? {}).flat());
    case 'permission_denied':
      return m.error_toast_permission_denied();
    case 'database':
      return m.error_toast_database();
    case 'business_rule':
    case 'conflict':
      return error.reason?.code === 'OTHER' ? m.refusal_other() : error.message;
    case 'exchange_rate':
      // Already in the language of the user
      return error.message;
    case 'unknown':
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
