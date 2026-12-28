import { commands, type FormationUsageView } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Which train formations use which owned vehicles, by formation name */
export function getFormationUsages(): Promise<SafeResult<FormationUsageView[]>> {
  return safeCmd(() => commands.getFormationUsages());
}
