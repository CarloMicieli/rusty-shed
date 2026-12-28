import { z } from 'zod';
import type { MaintenanceType } from '#lib/bindings.ts';
import { acceptedSparePart } from '#lib/features/spare-parts/index.ts';
import * as m from '#lib/paraglide/messages.js';
import { isPastOrToday } from '#lib/schemas/common.ts';
import { isSparePartCount } from '#lib/schemas/spare-parts-forms.ts';

// ---------------------------------------------------------------------------
// Schema for the Log Maintenance drawer.
// selectedLocoId and maintenanceType start as null (nothing selected yet) so use nullable+refine.
// datePerformed has a default (today) so uses plain string.min(1).
// ---------------------------------------------------------------------------

export const maintenanceSchema = z
  .object({
    selectedLocoId: z
      .string()
      .nullable()
      .refine((v) => v !== null && v.trim().length > 0, { error: () => m.error_required() }),
    datePerformed: z
      .string()
      .min(1, { error: () => m.error_required() })
      .refine(isPastOrToday, { error: () => m.purchase_validation_future_date() }),
    maintenanceType: z
      .custom<MaintenanceType>((type) => typeof type === 'string')
      .nullable()
      .refine((type) => Boolean(type), { error: () => m.maintenance_add_event_type_required() }),
    notes: z.string().default(''),
    initialCondition: z.string().default(''),
    nextMaintenanceDate: z.string().nullable().default(null),
    /** Empty when the service does not touch the stock */
    spareProductId: z.string().default(''),
    sparePieces: z.number().nullable().default(null)
  })
  .refine(
    ({ datePerformed, nextMaintenanceDate }) =>
      !nextMaintenanceDate || nextMaintenanceDate >= datePerformed,
    { path: ['nextMaintenanceDate'], error: () => m.maintenance_schedule_next_date_too_early() }
  )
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
