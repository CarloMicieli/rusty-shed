import { commands, type ManufacturerLogo } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export function getManufacturerLogos(): Promise<SafeResult<ManufacturerLogo[]>> {
  return safeCmd(() => commands.getManufacturerLogos());
}
