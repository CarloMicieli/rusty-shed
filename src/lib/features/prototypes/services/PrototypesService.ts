import {
  commands,
  type LiveryView,
  type LocalizedText,
  type PrototypeArgs,
  type PrototypeView,
  type RailwayCompany
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export interface PrototypesAndLiveries {
  prototypes: PrototypeView[];
  liveries: LiveryView[];
}

/** The prototypes and the liveries of every railway company */
export function getPrototypesAndLiveries(): Promise<SafeResult<PrototypesAndLiveries>> {
  return safeCmd(async () => {
    const lang = getLocale();
    const [prototypes, liveries] = await Promise.all([
      commands.getPrototypes(lang),
      commands.getLiveries(lang)
    ]);
    return { prototypes, liveries };
  });
}

/** Changes a prototype, or adds one when there is no id */
export function savePrototype(
  id: string | null,
  args: PrototypeArgs
): Promise<SafeResult<PrototypeView>> {
  return safeCmd(() =>
    id
      ? commands.updatePrototype(id, args, getLocale())
      : commands.createPrototype(args, getLocale())
  );
}

export function deletePrototype(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deletePrototype(id));
}

export function createLivery(
  companyId: string,
  names: LocalizedText
): Promise<SafeResult<LiveryView>> {
  return safeCmd(() => commands.createLivery(companyId, names, getLocale()));
}

export function renameLivery(id: string, names: LocalizedText): Promise<SafeResult<LiveryView>> {
  return safeCmd(() => commands.updateLivery(id, names, getLocale()));
}

export function deleteLivery(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteLivery(id));
}

export function getRailwayCompanies(): Promise<SafeResult<RailwayCompany[]>> {
  return safeCmd(() => commands.getRailwayCompanies());
}
