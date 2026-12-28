import * as m from '#lib/paraglide/messages.js';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { refusalMessage } from '#lib/shared/domain/refusals.ts';

/** What went wrong, with the reason of a refusal. The text of any other error is only in the log. */
export function importErrorMessage(error: NormalizedError): string {
  // The archive comes from a version of the app that wrote another format
  if (error.fields && 'version' in error.fields) return m.import_error_unsupported_version();
  const summary = errorSummary(error);
  const reason = error.reason && refusalMessage(error.reason);
  return reason ? `${summary} (${reason})` : summary;
}

function errorSummary({ kind }: NormalizedError): string {
  if (kind === 'not_found') return m['import.error.manifestMissing']();
  if (kind === 'database') return m['import.error.importFailed']();
  return m['import.error.analyzeFailed']();
}
