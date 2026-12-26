/**
 * Database backup service layer.
 *
 * Provides a typed wrapper for the database export Tauri command.
 */
import type { ExportDatabaseResponse } from '#lib/bindings.ts';
import type { SafeResult } from './errors';
import { safeInvoke } from './tauri';

export type { ExportDatabaseResponse };

/**
 * Export the database to a user-selected file path.
 */
export async function exportDatabase(
  destinationPath: string
): Promise<SafeResult<ExportDatabaseResponse>> {
  return safeInvoke<ExportDatabaseResponse>('export_database', {
    args: { destination_path: destinationPath }
  });
}
