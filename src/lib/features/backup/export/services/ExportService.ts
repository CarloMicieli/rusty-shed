import { commands, type ExportResult } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Asks where to save the archive. The data is null when the user cancels. */
export function chooseDestination(): Promise<SafeResult<string | null>> {
  return safeCmd(() => commands.openExportFileDialog());
}

export function exportArchive(destinationPath: string): Promise<SafeResult<ExportResult>> {
  return safeCmd(() => commands.executeExport(destinationPath));
}
