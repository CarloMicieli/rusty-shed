import * as m from '#lib/paraglide/messages.js';
import type { NormalizedError } from '#lib/shared/domain/index.ts';

/** What went wrong for the user, with what the backend tells, such as the record that is wrong */
export function importErrorMessage(error: NormalizedError): string {
  // The archive comes from a version of the app that wrote another format
  if (error.fields && 'version' in error.fields) return m.import_error_unsupported_version();
  const summary = errorSummary(error);
  // Only errors of the backend have an id, and those of a validation have no message of their own
  return error.errorId && error.kind !== 'validation' ? `${summary} (${error.message})` : summary;
}

function errorSummary({ kind }: NormalizedError): string {
  if (kind === 'not_found') return m['import.error.manifestMissing']();
  if (kind === 'database') return m['import.error.importFailed']();
  return m['import.error.analyzeFailed']();
}
