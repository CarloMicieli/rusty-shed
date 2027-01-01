import type { AppInfo } from '#lib/bindings.ts';
import { getAppInfo } from '#lib/services/app-shell.ts';
import { logged } from '#lib/shared/services/index.ts';

/** What the app tells about itself. The about section creates it. */
export class AboutState {
  #info = $state.raw<AppInfo | null>(null);
  #hasFailed = $state(false);

  /** Null until it is loaded */
  get info(): AppInfo | null {
    return this.#info;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  async load(): Promise<void> {
    this.#hasFailed = false;
    const result = await logged('[Settings] Failed to read the app details', getAppInfo());
    if (result.ok) this.#info = result.data;
    else this.#hasFailed = true;
  }
}
