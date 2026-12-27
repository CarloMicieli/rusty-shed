import { createContext } from 'svelte';
import type { ExportResult } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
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

  get isExporting(): boolean {
    return this.#isExporting;
  }

  /** Asks where to save the archive, and writes it. The data is null when the user cancels. */
  async export(): Promise<SafeResult<ExportResult | null>> {
    if (this.#isChoosing || this.#isExporting) return { ok: true, data: null };

    this.#isChoosing = true;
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
    return result;
  }
}

export const [getExportContext, setExportContext] = createContext<ExportState>();
