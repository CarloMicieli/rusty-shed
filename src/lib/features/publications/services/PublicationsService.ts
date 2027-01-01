import {
  commands,
  type CreatePublicationArgs,
  type MagazineSeriesView,
  type Ownership,
  type PublicationArgs,
  type PublicationPurchase,
  type PublicationView,
  type SellerView
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import { uploadImage } from '#lib/services/images.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export interface Library {
  publications: PublicationView[];
  series: MagazineSeriesView[];
}

/** A cover that was chosen, but not stored yet */
export interface CoverFile {
  fileName: string;
  fileData: number[];
}

/** Every publication, described in the language in use, with the magazines of the issues */
export function getLibrary(): Promise<SafeResult<Library>> {
  return safeCmd(async () => {
    const [publications, series] = await Promise.all([
      commands.getPublications(getLocale()),
      commands.getMagazineSeries()
    ]);
    return { publications, series };
  });
}

/** Returns the id of the new publication */
export function createPublication(publication: CreatePublicationArgs): Promise<SafeResult<string>> {
  return safeCmd(() => commands.createPublication(publication));
}

export function uploadCover(
  id: string,
  { fileName, fileData }: CoverFile
): Promise<SafeResult<unknown>> {
  return uploadImage({ kind: 'publication', id }, fileName, fileData);
}

export function updatePublication(
  id: string,
  publication: PublicationArgs
): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.updatePublication(id, publication));
}

/** Without an ownership, the publication is neither owned nor wanted */
export function setOwnership(
  id: string,
  ownership: Ownership | null
): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.setPublicationOwnership({ id, ownership }));
}

/** Corrects the purchase of an owned publication, or removes it */
export function setPurchase(
  id: string,
  purchase: PublicationPurchase | null
): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.setPublicationPurchase({ id, purchase }));
}

export function deletePublication(id: string): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.deletePublication(id));
}

export function renameSeries(id: string, newName: string): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.renameMagazineSeries({ id, newName }));
}

export function getSellers(): Promise<SafeResult<SellerView[]>> {
  return safeCmd(() => commands.getSellers());
}
