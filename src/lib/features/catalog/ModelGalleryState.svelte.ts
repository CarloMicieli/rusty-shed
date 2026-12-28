import type { RailwayModelImageId, RailwayModelImageView } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import {
  addModelImage,
  deleteModelImage,
  findModelImages,
  preferModelImage
} from '#lib/state/images.ts';

/** The images of a railway model, and the one on screen, which is not always the preferred one */
export class ModelGalleryState {
  #images = $state.raw<RailwayModelImageView[]>([]);
  /** Null to show the preferred one */
  #selectedId = $state<RailwayModelImageId | null>(null);
  #modelId: string | null = null;
  #request = 0;

  readonly #current = $derived(
    this.#images.find(({ id }) => id === this.#selectedId) ??
      this.#images.find(({ isPreferred }) => isPreferred) ??
      null
  );

  get images(): RailwayModelImageView[] {
    return this.#images;
  }

  /** The image on screen. Null when there are none. */
  get current(): RailwayModelImageView | null {
    return this.#current;
  }

  /** Reads the images of a model, and starts from the preferred one when it is another model */
  async load(modelId: string): Promise<void> {
    if (modelId !== this.#modelId) {
      this.#modelId = modelId;
      this.#images = [];
      this.#selectedId = null;
    }
    const request = ++this.#request;
    const images = await findModelImages(modelId);
    if (request === this.#request && images.ok) this.#images = images.data;
  }

  /** Shows another image, without making it the preferred one */
  select(id: RailwayModelImageId): void {
    this.#selectedId = id;
  }

  /** Adds an image and shows it */
  async add(fileName: string, fileData: number[]): Promise<SafeResult<unknown>> {
    return this.#change(
      (modelId) => addModelImage(modelId, fileName, fileData),
      (id) => (this.#selectedId = id)
    );
  }

  /** Deletes the image on screen, and goes back to the preferred one */
  async removeCurrent(): Promise<SafeResult<unknown>> {
    return this.#changeCurrent(deleteModelImage, () => (this.#selectedId = null));
  }

  /** Makes the image on screen the preferred one */
  async preferCurrent(): Promise<SafeResult<unknown>> {
    return this.#changeCurrent(preferModelImage, (id) => (this.#selectedId = id));
  }

  #changeCurrent(
    change: (modelId: string, id: RailwayModelImageId) => Promise<SafeResult<unknown>>,
    onChanged: (id: RailwayModelImageId) => void
  ): Promise<SafeResult<unknown>> {
    const id = this.#current?.id;
    if (!id) return Promise.resolve({ ok: true, data: null });
    return this.#change(
      (modelId) => change(modelId, id),
      () => onChanged(id)
    );
  }

  /** Reads the images again after a change, unless another model is on screen by then */
  async #change<T>(
    change: (modelId: string) => Promise<SafeResult<T>>,
    onChanged: (data: T) => void
  ): Promise<SafeResult<unknown>> {
    const modelId = this.#modelId;
    if (modelId === null) return { ok: true, data: null };

    const result = await change(modelId);
    if (!result.ok || modelId !== this.#modelId) return result;
    await this.load(modelId);
    if (modelId === this.#modelId) onChanged(result.data);
    return result;
  }
}
