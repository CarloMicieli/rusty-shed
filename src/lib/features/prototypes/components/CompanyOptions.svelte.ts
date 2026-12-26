import type { RailwayCompany } from '#lib/bindings.ts';
import { getRailwayCompanies } from '../services/PrototypesService';

/** The railway companies that a prototype or a livery can belong to */
export class CompanyOptions {
  #companies = $state.raw<RailwayCompany[]>([]);
  #request = 0;

  get companies(): RailwayCompany[] {
    return this.#companies;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    const result = await getRailwayCompanies();
    if (request !== this.#request) return;
    if (result.ok) this.#companies = result.data;
    else console.error('[Prototypes] Failed to load the companies:', result.error);
  }
}
