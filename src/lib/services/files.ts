import { homeDir } from '@tauri-apps/api/path';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { open, type PickerMode } from '@tauri-apps/plugin-dialog';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged, safeCmd } from '#lib/shared/services/index.ts';

/**
 * Asks for a file, and returns its path. The data is null when the user cancels. A phone shows its
 * photos when `pickerMode` is `image`, whatever their format.
 */
export function chooseFile(
  filterName: string,
  extensions: string[],
  pickerMode?: PickerMode
): Promise<SafeResult<string | null>> {
  return safeCmd(async () =>
    open({
      multiple: false,
      // The dialog opens somewhere else when the home folder is not known
      defaultPath: await homeDir().catch(() => undefined),
      filters: [{ name: filterName, extensions }],
      pickerMode
    })
  );
}

export interface FileDragHandlers {
  onEnter?: () => void;
  onLeave?: () => void;
  /** Takes the path of the first file. The files that the web page gets have no path. */
  onDrop: (path: string) => void;
}

/** Follows the files that are dragged over the window, until the returned function is called */
export function onFileDrag({ onEnter, onLeave, onDrop }: FileDragHandlers): () => void {
  let isActive = true;
  const listening = logged(
    '[Files] Failed to follow the dragged files',
    safeCmd(() =>
      getCurrentWebviewWindow().onDragDropEvent(({ payload }) => {
        if (!isActive) return;
        if (payload.type === 'enter') onEnter?.();
        else if (payload.type !== 'over') onLeave?.();
        if (payload.type === 'drop' && payload.paths.length > 0) onDrop(payload.paths[0]);
      })
    )
  );
  return () => {
    isActive = false;
    void listening.then((result) => result.ok && result.data());
  };
}
