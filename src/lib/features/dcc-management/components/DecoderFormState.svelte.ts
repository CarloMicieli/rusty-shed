import type { Manufacturer, NewDecoderArgs } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { createDecoder, getManufacturers } from '../services/DccService';

/** What the form for a decoder needs */
export class DecoderEditor {
  #manufacturers = $state.raw<Manufacturer[]>([]);
  #isLoading = $state(true);
  #hasFailed = $state(false);

  get manufacturers(): Manufacturer[] {
    return this.#manufacturers;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  async load(): Promise<void> {
    this.#isLoading = true;
    const result = await logged('[Dcc] Failed to load the manufacturers', getManufacturers());
    this.#isLoading = false;
    this.#hasFailed = !result.ok;
    if (result.ok) this.#manufacturers = result.data;
  }

  /** Returns the id of the decoder */
  create(decoder: NewDecoderArgs): Promise<SafeResult<string>> {
    return logged('[Dcc] Failed to add the decoder', createDecoder(decoder));
  }
}
