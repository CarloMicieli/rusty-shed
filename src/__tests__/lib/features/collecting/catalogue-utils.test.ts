import { describe, expect, it } from 'vitest';
import { catalogueDetails, catalogueModel } from '../../../collection/catalogue-fixture';
import { e656 } from '../prototypes/fixtures';
import type { AddModelFormState } from '#lib/features/collecting/types/AddModelFormTypes.ts';
import { catalogueExtrasFor, descriptionTexts } from '#lib/utils/catalogue-extras.ts';
import { toCatalogueModel, toFormFields } from '#lib/features/collecting/utils/catalogueMapper.ts';
import { summarizeDetails } from '#lib/features/collecting/utils/rollingStockDetailsSummary.ts';
import * as m from '#lib/paraglide/messages.js';
import {
  addCollectionSchema,
  rollingStockEntrySchema
} from '#lib/features/collecting/schemas/collection-form.ts';

const formOf = (overrides: Partial<AddModelFormState> = {}) =>
  ({ ...toFormFields(catalogueModel), ...overrides }) as AddModelFormState;

describe('toCatalogueModel', () => {
  it('leaves out the vehicles that the user would have to complete', () => {
    const [vehicle] = catalogueModel.rollingStocks;
    const incomplete = { ...vehicle, prototype: null, category: null, subcategory: null };
    const model = toCatalogueModel({ ...catalogueModel, rollingStocks: [vehicle, incomplete] });

    expect(model.rollingStocks).toHaveLength(1);
    expect(model.incompleteCount).toBe(1);
  });
});

describe('toFormFields', () => {
  it('leaves the category for the user to choose when it is unknown', () => {
    const fields = toFormFields({
      ...catalogueModel,
      rollingStocks: [{ ...catalogueModel.rollingStocks[0], category: null, subcategory: null }]
    });

    expect(fields.rollingStocks[0]).toMatchObject({ category: null, roadNumber: '' });
    expect(rollingStockEntrySchema.safeParse(fields.rollingStocks[0]).success).toBe(false);
  });

  it('leaves the prototype for the user to choose when the class is unknown', () => {
    const [entry] = toFormFields({
      ...catalogueModel,
      rollingStocks: [{ ...catalogueModel.rollingStocks[0], seriesCode: '' }]
    }).rollingStocks;

    expect(entry).toMatchObject({ prototypeId: null, newPrototype: null });
    expect(rollingStockEntrySchema.safeParse(entry).success).toBe(false);
  });

  it('keeps only what differs from a known prototype', () => {
    const vehicle = (friendlyName: string) =>
      toFormFields({
        ...catalogueModel,
        rollingStocks: [
          {
            ...catalogueModel.rollingStocks[0],
            subcategory: 'ELECTRIC_LOCOMOTIVE',
            details: { ...catalogueDetails, friendlyName },
            prototype: e656 as never
          }
        ]
      }).rollingStocks[0];

    expect(vehicle('Caimano')).toMatchObject({
      prototypeId: e656.id,
      newPrototype: null,
      category: 'LOCOMOTIVE',
      type: '',
      friendlyName: ''
    });
    expect(vehicle('Camilla').friendlyName).toBe('Camilla');
  });
});

describe('catalogueExtrasFor', () => {
  it('returns the extras of the model they were retrieved for', () => {
    expect(catalogueExtrasFor(formOf())?.deliveryDate).toBe('2019/05');
    expect(catalogueExtrasFor(formOf({ productCode: ' 1680 ' }))).not.toBeNull();
  });

  it('drops them when the form is now about another model', () => {
    expect(catalogueExtrasFor(formOf({ productCode: '1681' }))).toBeNull();
    expect(catalogueExtrasFor(formOf({ manufacturerId: 'trn:manufacturer:roco' }))).toBeNull();
    expect(catalogueExtrasFor(formOf({ catalogue: null }))).toBeNull();
  });
});

describe('descriptionTexts', () => {
  it('keeps every text of the catalogue in its own language', () => {
    expect(descriptionTexts(formOf())).toEqual(catalogueModel.descriptions);
  });

  it('saves an edited description in the language in use only', () => {
    expect(descriptionTexts(formOf({ description: ' Two railcars ' }))).toEqual({
      ...catalogueModel.descriptions,
      en: 'Two railcars'
    });
  });

  it('leaves out the texts in other languages that are too long to be saved', () => {
    const form = formOf({ description: 'Short' });
    form.catalogue!.descriptions = { ...catalogueModel.descriptions, it: 'x'.repeat(501) };
    expect(descriptionTexts(form)).toEqual({ en: 'Short', it: null, de: null, fr: null });
  });

  it('ignores the catalogue when the form is about another model', () => {
    expect(descriptionTexts(formOf({ productCode: '1681', description: 'Other' }))).toEqual({
      en: 'Other',
      it: null,
      de: null,
      fr: null
    });
  });
});

describe('summarizeDetails', () => {
  it('lists the known details only', () => {
    const rows = summarizeDetails(catalogueDetails, 'ELECTRIC_MULTIPLE_UNIT');

    expect(rows).toContainEqual({ label: m.catalogue_details_length(), value: '315 mm' });
    expect(rows).toContainEqual({ label: m.specs_drawer_field_dcc_interface(), value: 'PLUX 22' });
    expect(rows).toContainEqual({
      label: m.vehicle_interior_lights(),
      value: m.catalogue_details_no()
    });
    const labels = rows.map((row) => row.label);
    expect(labels).not.toContain(m.specs_drawer_field_digital_shunting());
    expect(labels).not.toContain(m.specs_drawer_field_coupling_socket());
  });

  it('leaves out what is not saved for the category', () => {
    const labels = summarizeDetails(catalogueDetails, 'FREIGHT_CAR').map((row) => row.label);

    expect(labels).toContain(m.rolling_stock_field_livery());
    expect(labels).not.toContain(m.rolling_stock_field_depot());
    expect(labels).not.toContain(m.specs_drawer_field_control_type());
  });
});

describe('add collection validation', () => {
  it('requires the type of a locomotive', () => {
    const entry = { ...formOf().rollingStocks[0], category: 'LOCOMOTIVE', type: '' };
    const result = rollingStockEntrySchema.safeParse(entry);

    expect(result.error?.issues[0].path).toEqual(['type']);
    expect(rollingStockEntrySchema.safeParse({ ...entry, type: 'STEAM_LOCOMOTIVE' }).success).toBe(
      true
    );
  });

  it('limits the length of the description', () => {
    const result = addCollectionSchema.shape.description.safeParse('x'.repeat(501));

    expect(result.success).toBe(false);
  });
});
