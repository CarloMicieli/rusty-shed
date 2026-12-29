import { commands, type RailwayCompanyLogo } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export function getRailwayCompanyLogos(): Promise<SafeResult<RailwayCompanyLogo[]>> {
  return safeCmd(() => commands.getRailwayCompanyLogos());
}
