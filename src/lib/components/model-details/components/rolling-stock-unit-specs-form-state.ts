/** Form slice used by the rolling-stock tab spec grid (mirrors editor state). */
export interface RollingStockUnitSpecsFormState {
  seriesCode: string;
  roadNumber: string;
  friendlyName: string;
  livery: string;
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
  category: string | null;
  subcategory: string | null;
  serviceLevel: string | null;
  subcategoryFlashed: boolean;
}

/** What the collector fitted to their own vehicle, as opposed to what it left the factory with. */
export interface InstalledParts {
  dccAddress: number | null;
  decoder: string | null;
  coupler: string | null;
}
