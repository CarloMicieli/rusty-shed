import type { ImportMode, ImportPreviewResponse, ImportResultResponse } from '#lib/bindings.ts';
import { onFileDrag } from '#lib/services/files.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/ImportService';

/**
 * The import of an archive: choosing it, checking it, and adding its records.
 *
 * The component that shows the import creates it.
 */
export class ImportState {
  /** The backend keeps the archive open until the import ends or is cancelled */
  #sessionId: string | null = null;
  #preview = $state.raw<ImportPreviewResponse | null>(null);
  #result = $state.raw<ImportResultResponse | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #step = $state<'choosing' | 'reading' | 'importing' | null>(null);
  #request = 0;

  /** What the archive would add. Null until it is read. */
  get preview(): ImportPreviewResponse | null {
    return this.#preview;
  }

  /** What was added. Null until the import has ended. */
  get result(): ImportResultResponse | null {
    return this.#result;
  }

  /** Why the archive could not be read or imported. Another one can be chosen. */
  get error(): NormalizedError | null {
    return this.#error;
  }

  /** While the dialog of the system is open */
  get isChoosing(): boolean {
    return this.#step === 'choosing';
  }

  get isReading(): boolean {
    return this.#step === 'reading';
  }

  /** It can't be cancelled then */
  get isImporting(): boolean {
    return this.#step === 'importing';
  }

  /** Asks for an archive and reads it, unless the user cancels */
  async choose(filterName: string): Promise<void> {
    if (this.#step) return;

    const request = ++this.#request;
    this.#step = 'choosing';
    const chosen = await logged(
      '[Import] Failed to ask for the archive',
      service.chooseArchive(filterName)
    );
    if (request !== this.#request) return;

    this.#step = null;
    if (!chosen.ok) this.#error = chosen.error;
    else if (chosen.data) await this.read(chosen.data);
  }

  /** Reads a file that is dropped on the window, until the returned function is called */
  readDropped(): () => void {
    return onFileDrag({
      onDrop: (path) => {
        if (!this.#step) void this.read(path);
      }
    });
  }

  async read(path: string): Promise<void> {
    this.#reset();
    const request = this.#request;
    this.#step = 'reading';

    const analyzed = await logged(
      '[Import] Failed to read the archive',
      service.analyzeImportPackage(path)
    );
    if (request !== this.#request) {
      // It was cancelled before its session was known
      if (analyzed.ok) await this.#endSession(analyzed.data.sessionId);
      return;
    }
    if (!analyzed.ok) return this.#fail(analyzed.error);

    this.#sessionId = analyzed.data.sessionId;
    const preview = await logged(
      '[Import] Failed to check the archive',
      service.getImportPreview(this.#sessionId)
    );
    if (request !== this.#request) return;
    if (!preview.ok) return this.#fail(preview.error);

    this.#step = null;
    this.#preview = preview.data;
  }

  /** Adds the records of the preview to the current ones, or replaces those with them */
  async import(mode: ImportMode): Promise<void> {
    if (!this.#sessionId || this.#step) return;

    this.#step = 'importing';
    const imported = await logged(
      '[Import] Failed to import',
      service.executeImport(this.#sessionId, mode)
    );
    if (!imported.ok) return this.#fail(imported.error);

    this.#step = null;
    this.#sessionId = null;
    this.#result = imported.data;
  }

  /** Starts over. An import that is running goes on. */
  async cancel(): Promise<void> {
    if (this.isImporting) return;

    const sessionId = this.#sessionId;
    this.#reset();
    if (sessionId) await this.#endSession(sessionId);
  }

  async #endSession(sessionId: string): Promise<void> {
    await logged('[Import] Failed to end the session', service.cancelImportSession(sessionId));
  }

  /** Goes back to the first step */
  #fail(error: NormalizedError): void {
    this.#reset();
    this.#error = error;
  }

  #reset(): void {
    this.#request++;
    this.#step = null;
    this.#sessionId = null;
    this.#preview = null;
    this.#result = null;
    this.#error = null;
  }
}
