import { homeDir } from '@tauri-apps/api/path';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { open } from '@tauri-apps/plugin-dialog';
import {
  commands,
  type AnalyzeImportPackageResponse,
  type CancelImportSessionResponse,
  type ImportPreviewResponse,
  type ImportResultResponse
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged, safeCmd } from '#lib/shared/services/index.ts';

/** Asks for an archive. The data is null when the user cancels. */
export function chooseArchive(filterName: string): Promise<SafeResult<string | null>> {
  return safeCmd(async () =>
    open({
      multiple: false,
      defaultPath: await homeDir(),
      filters: [{ name: filterName, extensions: ['zip', 'tar.gz', 'tgz'] }]
    })
  );
}

/**
 * Calls the handler with the path of a file that is dropped on the window, until the returned
 * function is called. The files that the web page gets when one is dropped have no path.
 */
export function onFileDrop(handler: (path: string) => void): () => void {
  let isActive = true;
  const listening = logged(
    '[Import] Failed to follow the dropped files',
    safeCmd(() =>
      getCurrentWebviewWindow().onDragDropEvent(({ payload }) => {
        if (isActive && payload.type === 'drop' && payload.paths.length > 0) {
          handler(payload.paths[0]);
        }
      })
    )
  );
  return () => {
    isActive = false;
    void listening.then((result) => result.ok && result.data());
  };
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
