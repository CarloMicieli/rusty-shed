import type { OwnValues, RollingStockCategory, ServiceLevel } from '#lib/bindings.ts';

/** Form slice used by the rolling-stock tab spec grid (mirrors editor state). */
export interface RollingStockUnitSpecsFormState {
  railwayCompanyId: string;
  prototypeId: string;
  liveryId: string | null;
  roadNumber: string;
  depot: string;
  control: string;
  dccInterface: string;
  couplingSocket: string;
  closeCouplers: boolean | null;
  digitalShunting: boolean | null;
  flywheelFitted: boolean | null;
  sprungBuffers: boolean | null;
  bodyShell: string;
  chassis: string;
  interiorLights: string;
  lights: string;
  /** Millimetres; shown only, the editor has no field for it */
  minimumRadius: string;
  category: RollingStockCategory | null;
  /** The type and the class of the vehicle, whether they are its own or of the prototype */
  subcategory: string | null;
  serviceLevel: ServiceLevel | null;
  /** What differs from the prototype */
  ownValues: OwnValues;
}

/** What the collector fitted to their own vehicle, as opposed to what it left the factory with. */
export interface InstalledParts {
  dccAddress: number | null;
  decoder: string | null;
  coupler: string | null;
}
