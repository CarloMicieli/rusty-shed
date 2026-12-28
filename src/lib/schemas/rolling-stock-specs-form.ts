import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';
import {
  featureFlagSchema,
  controlSchema,
  dccInterfaceSchema,
  couplingSocketSchema,
  bodyShellChassisTypeSchema,
  serviceLevelSchema
} from './railway-model';

export const rollingStockSpecsSchema = z.object({
  prototypeId: z.string().min(1, { error: () => m.prototypes_validation_required() }),
  liveryId: z.string().nullable().default(null),
  type: z.string().default(''),
  serviceLevel: z.union([serviceLevelSchema, z.literal('')]).default(''),
  friendlyName: z.string().default(''),
  roadNumber: z.string().default(''),
  depot: z.string().default(''),
  flywheelFitted: featureFlagSchema.default('NOT_APPLICABLE'),
  sprungBuffers: featureFlagSchema.default('NOT_APPLICABLE'),
  bodyShell: z.union([bodyShellChassisTypeSchema, z.literal('')]).default(''),
  chassis: z.union([bodyShellChassisTypeSchema, z.literal('')]).default(''),
  interiorLights: featureFlagSchema.default('NOT_APPLICABLE'),
  lights: featureFlagSchema.default('NOT_APPLICABLE'),
  dccInterface: z.union([dccInterfaceSchema, z.literal('')]).default(''),
  control: z.union([controlSchema, z.literal('')]).default(''),
  couplingSocket: z.union([couplingSocketSchema, z.literal('')]).default(''),
  closeCouplers: featureFlagSchema.default('NOT_APPLICABLE'),
  digitalShunting: featureFlagSchema.default('NOT_APPLICABLE'),
  selectedCouplerTypeId: z.string().nullable().default(null),
  lengthMm: z
    .number()
    .positive({ error: () => m.input_invalid_length() })
    .nullable()
    .default(null),
  minimumRadius: z
    .number()
    .nonnegative({ error: () => m.input_invalid_length() })
    .nullable()
    .default(null),
  isDummy: featureFlagSchema.default('NOT_APPLICABLE')
});

export type RollingStockSpecsFormData = z.infer<typeof rollingStockSpecsSchema>;
