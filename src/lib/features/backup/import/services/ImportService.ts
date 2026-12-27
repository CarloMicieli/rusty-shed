import {
  commands,
  type AnalyzeImportPackageResponse,
  type CancelImportSessionResponse,
  type ImportPreviewResponse,
  type ImportResultResponse
} from '#lib/bindings.ts';
import { chooseFile } from '#lib/services/files.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Asks for an archive. The data is null when the user cancels. */
export function chooseArchive(filterName: string): Promise<SafeResult<string | null>> {
  return chooseFile(filterName, ['zip', 'tar.gz', 'tgz']);
}

/** Opens an archive, and starts the session that the other functions take */
export function analyzeImportPackage(
  filePath: string
): Promise<SafeResult<AnalyzeImportPackageResponse>> {
  return safeCmd(() => commands.analyzeImportPackage({ filePath }));
}

export function getImportPreview(sessionId: string): Promise<SafeResult<ImportPreviewResponse>> {
  return safeCmd(() => commands.getImportPreview({ sessionId }));
}

export function executeImport(sessionId: string): Promise<SafeResult<ImportResultResponse>> {
  return safeCmd(() => commands.executeImport({ sessionId }));
}

export function cancelImportSession(
  sessionId: string
): Promise<SafeResult<CancelImportSessionResponse>> {
  return safeCmd(() => commands.cancelImportSession({ sessionId }));
}
