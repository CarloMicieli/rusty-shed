import { z } from 'zod';
import { acceptedSparePart } from '$lib/features/spare-parts/utils/spare-parts';
import * as m from '$lib/paraglide/messages.js';
import { isSparePartCount } from './spare-parts-forms';

// ---------------------------------------------------------------------------
// Schema for the Log Maintenance drawer.
// selectedLocoId starts as null (no loco selected yet) so uses nullable+refine.
// datePerformed has a default (today) so uses plain string.min(1).
// ---------------------------------------------------------------------------

export const maintenanceSchema = z
  .object({
    selectedLocoId: z
      .string()
      .nullable()
      .refine((v): v is string => v !== null && v.trim().length > 0, m.error_required()),
    datePerformed: z.string().min(1, m.error_required()),
    maintenanceType: z.string().nullable().default(null),
    notes: z.string().default(''),
    initialCondition: z.string().default(''),
    nextMaintenanceDate: z.string().nullable().default(null),
    /** Empty when the service does not touch the stock */
    spareProductId: z.string().default(''),
    sparePieces: z.number().nullable().default(null)
  })
  .superRefine(({ maintenanceType, spareProductId, sparePieces }, context) => {
    if (!acceptedSparePart(maintenanceType) || !spareProductId) return;
    if (!isSparePartCount(sparePieces)) {
      context.addIssue({
        code: 'custom',
        path: ['sparePieces'],
        message: m.spare_parts_validation_count()
      });
    }
  });

export type MaintenanceFormData = z.infer<typeof maintenanceSchema>;
