/** Zod schemas of the railway model enums, shared by the forms. They mirror the types of bindings.ts. */

import { z } from 'zod';

export const powerMethodSchema = z.enum(['AC', 'DC', 'TRIX_EXPRESS']);

export const scaleSchema = z.enum(['H0', 'H0m', 'H0e', 'N', 'TT', 'Z', 'G', '1', '0', '00']);

export const categorySchema = z.enum([
  'LOCOMOTIVES',
  'TRAIN_SETS',
  'STARTER_SETS',
  'FREIGHT_CARS',
  'PASSENGER_CARS',
  'ELECTRIC_MULTIPLE_UNITS',
  'RAILCARS'
]);

export const controlSchema = z.enum(['DCC_READY', 'DCC_FITTED', 'DCC_SOUND', 'NO_DCC']);

export const serviceLevelSchema = z.enum([
  'FIRST',
  'SECOND',
  'THIRD',
  'FIRST_SECOND',
  'SECOND_THIRD',
  'FIRST_SECOND_THIRD'
]);

export const dccInterfaceSchema = z.enum([
  'NEM_651',
  'NEM_652',
  'NEM_654',
  'PLUX_8',
  'PLUX_12',
  'PLUX_16',
  'PLUX_22',
  'NEXT_18',
  'NEXT_18_S',
  'MTC_21',
  'WIRES'
]);

export const couplingSocketSchema = z.enum([
  'NONE',
  'NEM_355',
  'NEM_356',
  'NEM_357',
  'NEM_359',
  'NEM_360',
  'NEM_362',
  'NEM_365'
]);

export const featureFlagSchema = z.enum(['YES', 'NO', 'NOT_APPLICABLE']);

export const bodyShellChassisTypeSchema = z.enum(['PLASTIC', 'METAL_DIE_CAST']);
