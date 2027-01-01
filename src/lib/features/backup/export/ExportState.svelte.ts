import { createContext } from 'svelte';
import type { ExportResult } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { isContentAddress } from '#lib/utils/content-address.ts';
import * as service from './services/ExportService';

/**
 * The export of everything to an archive.
 *
 * The root layout keeps it, so an export that is still running is shown as such after visiting
 * other pages.
 */
export class ExportState {
  #isExporting = $state(false);
  #isChoosing = false;
  #leftBrokenFile = false;

  get isExporting(): boolean {
    return this.#isExporting;
  }

  /**
   * Whether the last export failed after Android had created its file. That one stays, and is not
   * an archive.
   */
  get leftBrokenFile(): boolean {
    return this.#leftBrokenFile;
  }

  /** Asks where to save the archive, and writes it. The data is null when the user cancels. */
  async export(): Promise<SafeResult<ExportResult | null>> {
    if (this.#isChoosing || this.#isExporting) return { ok: true, data: null };

    this.#isChoosing = true;
    this.#leftBrokenFile = false;
    const destination = await logged(
      '[Export] Failed to ask for the destination',
      service.chooseDestination()
    );
    this.#isChoosing = false;
    if (!destination.ok) return destination;
    if (!destination.data) return { ok: true, data: null };

    this.#isExporting = true;
    const result = await logged(
      '[Export] Failed to write the archive',
      service.exportArchive(destination.data)
    );
    this.#isExporting = false;
    this.#leftBrokenFile = !result.ok && isContentAddress(destination.data);
    return result;
  }
}

export const [getExportContext, setExportContext] = createContext<ExportState>();
