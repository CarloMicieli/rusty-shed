import { onFileDrag } from '#lib/services/files.ts';
import { readImage, readOriginal, showImage } from '#lib/services/images.ts';
import { logged } from '#lib/shared/services/index.ts';
import {
  AVIF_TYPE,
  fileNameOf,
  imageTypeOf,
  isImageType,
  isTooLarge
} from '#lib/utils/image-types.ts';

export interface DropHandlers {
  /** The window reports every drop, also those that are not for this panel */
  isTarget: () => boolean;
  /** Takes the file and the URL that shows it */
  onDropped: (file: File, src: string) => void;
  onRefused: (reason: 'format' | 'size' | 'invalid' | 'unreadable') => void;
}

/** The image that a panel shows, and the files that are dropped on it. The panel creates it. */
export class ImagePanelState {
  #url = $state.raw<string | null>(null);
  #isDraggedOver = $state(false);
  /** The same as `#url`, to be read without depending on it */
  #current: string | null = null;
  #path: string | null = null;
  #request = 0;

  /** The URL of the image. Null until it is read, or when it can't be. */
  get url(): string | null {
    return this.#url;
  }

  get isDraggedOver(): boolean {
    return this.#isDraggedOver;
  }

  set isDraggedOver(value: boolean) {
    this.#isDraggedOver = value;
  }

  /** Reads the file, also when it is the same one, as another image may have replaced it */
  async show(path: string | null): Promise<void> {
    const request = ++this.#request;
    // The old version stays until the new one is read, but not the image of something else
    if (path !== this.#path) this.#setUrl(null);
    this.#path = path;
    if (!path) return;

    const image = await logged('[Images] Failed to read an image', readImage(path));
    if (request !== this.#request) return;
    this.#setUrl(image.ok ? URL.createObjectURL(image.data) : null);
  }

  /** Follows the files that are dragged over the window, until the returned function is called */
  followDrags(handlers: DropHandlers): () => void {
    return onFileDrag({
      onEnter: () => (this.#isDraggedOver = handlers.isTarget()),
      onLeave: () => (this.#isDraggedOver = false),
      onDrop: (path) => {
        if (handlers.isTarget()) void this.#readDropped(path, handlers);
      }
    });
  }

  /** Checks a dropped file, wherever it comes from */
  accept(file: File, handlers: DropHandlers): void {
    if (!isImageType(file.type)) handlers.onRefused('format');
    else if (isTooLarge(file.size)) handlers.onRefused('size');
    else if (file.type === AVIF_TYPE) void this.#acceptAvif(file, handlers);
    else handlers.onDropped(file, URL.createObjectURL(file));
  }

  /** Forgets the image, when the panel goes away */
  destroy(): void {
    this.#request++;
    this.#setUrl(null);
  }

  async #acceptAvif(file: File, { onDropped, onRefused }: DropHandlers): Promise<void> {
    const src = await logged('[Images] Failed to show a dropped file', showImage(file));
    if (src.ok) onDropped(file, src.data);
    else onRefused(src.error.kind === 'business_rule' ? 'invalid' : 'unreadable');
  }

  async #readDropped(path: string, handlers: DropHandlers): Promise<void> {
    const type = imageTypeOf(path);
    if (!type) return handlers.onRefused('format');

    const image = await logged('[Images] Failed to read a dropped file', readOriginal(path));
    if (image.ok) this.accept(new File([image.data], fileNameOf(path), { type }), handlers);
    else handlers.onRefused('unreadable');
  }

  #setUrl(url: string | null): void {
    if (this.#current) URL.revokeObjectURL(this.#current);
    this.#current = url;
    this.#url = url;
  }
}
