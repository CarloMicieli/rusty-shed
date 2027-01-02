import type { LiveryView, RollingStockCategory, ServiceLevel } from '#lib/bindings.ts';
import { filterLiveries, hasServiceLevel } from '#lib/utils/prototypes.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import type { SpecsSection } from '../specs-sections';
import * as m from '#lib/paraglide/messages.js';
import type { RollingStock } from '#lib/types/railway-model.ts';
import type { RollingStockEditor, RsFormState, SpecField } from '../RollingStockEditor.svelte';
import {
  getControlOptions,
  getCouplingSocketOptions,
  getDccInterfaceOptions,
  getCategoryOptions,
  getServiceLevelOptions,
  getSubcategoryOptions,
  type LabelledOption
} from '#lib/utils/vehicle-options.ts';
import { orReject, type Field, type FieldEdit } from '#lib/utils/fields.ts';
import { isCarCategory, seriesLabel, type SharedFacts } from '#lib/utils/rolling-stock-summary.ts';
import type { InstalledParts } from '../components/rolling-stock-unit-specs-form-state';

export interface UnitFieldsContext {
  editor: RollingStockEditor;
  /** False when the page is only for reading */
  editable: boolean;
  liveries: LiveryView[] | null;
  installed: InstalledParts;
  /** What the tiles or the header of the section already say */
  shared: SharedFacts;
  /** The only vehicle of the model has its length and its radius in the tiles */
  isSingle: boolean;
  onOpenSpecs: (section: SpecsSection) => void;
  onOpenDecoder: () => void;
}

export interface UnitFields {
  roadNumber: Field;
  /** The class with its series and nickname, or null when the header says it all */
  series: Field | null;
  type: Field;
  /** Null for what has no classes, such as a locomotive */
  serviceLevel: Field | null;
  length: Field;
  /** The other main fields, there even when empty */
  main: Field[];
  /** Everything else, only when recorded */
  recorded: Field[];
}

/** Gives the empty option a name, as "—" says nothing on its own */
export function withEmptyLabel(
  options: LabelledOption[],
  label = m.collection_item_not_recorded()
): LabelledOption[] {
  return [{ id: '', label }, ...options.filter((option) => option.id !== '')];
}

/** Says the unit a length is typed in, which is the one it is shown in */
export function lengthInputHint(): string {
  return regionalManager.unitSystem === 'Imperial'
    ? m.spec_length_input_hint_inches()
    : m.spec_length_input_hint();
}

export function labelOf(options: LabelledOption[], id: string | null | undefined): string | null {
  return id ? (options.find((option) => option.id === id)?.label ?? id) : null;
}

export function liveryOptions(liveries: LiveryView[], companyId: string): LabelledOption[] {
  return withEmptyLabel(
    filterLiveries(liveries, { companyId }).map(({ id, name }) => ({ id, label: name }))
  );
}

function yesNo(value: boolean | null | undefined): string | null {
  if (value === null || value === undefined) return null;
  return value ? m.boolean_yes() : m.boolean_no();
}

function materialLabel(value: string | null | undefined): string | null {
  if (value === 'PLASTIC') return m.model_detail_chassis_plastic();
  if (value === 'METAL_DIE_CAST') return m.model_detail_chassis_metal_die_cast();
  return value || null;
}

export function unitFields(unit: RollingStock, context: UnitFieldsContext): UnitFields {
  const { editor, installed, shared, isSingle } = context;
  // Until the specs arrive, what is already known can only be read
  const form: RsFormState | undefined = context.editable
    ? editor.formState.get(unit.id)
    : undefined;
  const category = unit.category as RollingStockCategory | null;
  const isPowered = !isCarCategory(category);

  const whenEditable = (edit: FieldEdit): FieldEdit | undefined => (form ? edit : undefined);

  const inDrawer = (section: SpecsSection) =>
    whenEditable({ kind: 'open', onOpen: () => context.onOpenSpecs(section) });

  function spec(
    id: SpecField,
    label: string,
    value: string | null,
    options: LabelledOption[]
  ): Field {
    return {
      id,
      label,
      value: labelOf(options, value),
      edit: whenEditable({
        kind: 'pick',
        value: value ?? '',
        options: withEmptyLabel(options),
        onSelect: (choice) => orReject(editor.saveSpec(unit.id, id, choice))
      })
    };
  }

  function yesNoSpec(id: SpecField, label: string, value: boolean | null): Field {
    return {
      id,
      label,
      value: yesNo(value),
      edit: whenEditable({
        kind: 'pick',
        value: value === null ? '' : value ? 'YES' : 'NO',
        options: withEmptyLabel([
          { id: 'YES', label: m.boolean_yes() },
          { id: 'NO', label: m.boolean_no() }
        ]),
        onSelect: (choice) =>
          orReject(editor.saveSpec(unit.id, id, choice === '' ? null : choice === 'YES'))
      })
    };
  }

  function typeField(): Field {
    const options = getSubcategoryOptions(category);
    const categoryLabel =
      labelOf(getCategoryOptions(), category) ?? unit.rolling_stock_type ?? null;
    const shown = labelOf(options, unit.subcategory) ?? categoryLabel;
    return {
      id: 'type',
      label: m.rolling_stock_field_type(),
      value: shown,
      edit:
        options.length > 0
          ? whenEditable({
              kind: 'pick',
              value: form?.subcategory ?? '',
              options: withEmptyLabel(options, m.rolling_stock_as_prototype()),
              display: (id) => labelOf(options, id) ?? categoryLabel ?? '—',
              onSelect: (id) =>
                orReject(editor.savePrototypeChanges(unit.id, { rollingStockType: id || null }))
            })
          : undefined
    };
  }

  function seriesField(): Field | null {
    const nickname = unit.friendly_name ? `"${unit.friendly_name}"` : null;
    const value = [shared.series && !isSingle ? null : seriesLabel(unit), nickname]
      .filter(Boolean)
      .join(' · ');
    return value
      ? { id: 'series', label: m.prototypes_class(), value, edit: inDrawer('prototype') }
      : null;
  }

  const serviceLevels = getServiceLevelOptions();
  const serviceLevel: Field | null =
    hasServiceLevel(category) || unit.service_level
      ? {
          id: 'serviceLevel',
          label: m.rolling_stock_field_service_level(),
          value: labelOf(serviceLevels, unit.service_level),
          edit: whenEditable({
            kind: 'pick',
            value: form?.serviceLevel ?? '',
            options: withEmptyLabel(serviceLevels, m.rolling_stock_as_prototype()),
            onSelect: (id) =>
              orReject(
                editor.savePrototypeChanges(unit.id, {
                  serviceLevel: (id || null) as ServiceLevel | null
                })
              )
          })
        }
      : null;

  const { liveries } = context;
  const livery: Field = {
    id: 'livery',
    label: m.livery(),
    value: unit.livery || null,
    // Without the list there is nothing to choose from
    edit:
      form && liveries
        ? {
            kind: 'pick',
            value: form.liveryId ?? '',
            options: liveryOptions(liveries, form.railwayCompanyId),
            noResults: m.liveries_no_results(),
            onSelect: (id) =>
              orReject(editor.savePrototypeChanges(unit.id, { liveryId: id || null }))
          }
        : undefined
  };
  const depot: Field = {
    id: 'depot',
    label: m.depot(),
    value: unit.depot || null,
    edit: whenEditable({
      kind: 'text',
      value: unit.depot ?? '',
      onSave: (value) => orReject(editor.saveIdentification(unit.id, 'depot', value.trim(), unit))
    })
  };
  const control = spec('control', m.control_type(), unit.control_type, getControlOptions());
  const dccInterface = spec(
    'dccInterface',
    m.dcc_interface(),
    unit.dcc_interface,
    getDccInterfaceOptions()
  );

  const main: Field[] = [];
  const recorded: Field[] = [];
  if (isSingle || !shared.livery) main.push(livery);
  // They don't apply to a car, but what was recorded for one is not hidden
  (isPowered ? main : recorded).push(depot);
  if (!isPowered || !shared.control) (isPowered ? main : recorded).push(control);
  if (!isPowered || !shared.dccInterface) (isPowered ? main : recorded).push(dccInterface);

  recorded.push(
    spec(
      'couplingSocket',
      m.specs_drawer_field_coupling_socket(),
      unit.coupling_type,
      getCouplingSocketOptions()
    ),
    yesNoSpec('closeCouplers', m.rolling_stock_field_close_couplers(), unit.close_couplers),
    yesNoSpec('digitalShunting', m.rolling_stock_field_digital_shunting(), unit.digital_shunting),
    {
      id: 'bodyShell',
      label: m.specs_drawer_field_body_material(),
      value: materialLabel(unit.body_shell),
      edit: inDrawer('technical')
    },
    {
      id: 'chassis',
      label: m.specs_drawer_field_chassis_material(),
      value: materialLabel(unit.chassis),
      edit: inDrawer('technical')
    },
    {
      id: 'flywheel',
      label: m.specs_drawer_field_flywheel(),
      value: yesNo(unit.flywheel_fitted),
      edit: inDrawer('technical')
    },
    {
      id: 'lights',
      label: m.specs_drawer_field_lighting(),
      value: yesNo(unit.lights),
      edit: inDrawer('technical')
    },
    {
      id: 'interiorLights',
      label: m.vehicle_interior_lights(),
      value: yesNo(unit.interior_lights),
      edit: inDrawer('technical')
    },
    {
      id: 'sprungBuffers',
      label: m.specs_drawer_field_sprung_buffers(),
      value: yesNo(unit.sprung_buffers),
      edit: inDrawer('technical')
    },
    {
      id: 'dummy',
      label: m.specs_drawer_field_is_dummy(),
      value: unit.is_dummy ? m.boolean_yes() : null,
      edit: inDrawer('control')
    }
  );
  // The tile has the largest one only
  if (!isSingle && !shared.minimumRadius) {
    recorded.push({
      id: 'minimumRadius',
      label: m.vehicle_minimum_radius(),
      value: unit.minimum_radius_mm ? regionalManager.formatLength(unit.minimum_radius_mm) : null,
      edit: inDrawer('technical')
    });
  }
  const decoderEdit: FieldEdit | undefined = context.editable
    ? { kind: 'open', onOpen: context.onOpenDecoder }
    : undefined;
  recorded.push(
    {
      id: 'dccAddress',
      label: m.dcc_management_table_address(),
      value: installed.dccAddress !== null ? String(installed.dccAddress) : null,
      edit: decoderEdit
    },
    {
      id: 'decoder',
      label: m.dcc_management_decoder_label(),
      value: installed.decoder,
      edit: decoderEdit
    },
    {
      id: 'coupler',
      label: m.vehicle_fitted_coupler(),
      value: installed.coupler,
      edit: inDrawer('coupling')
    }
  );

  return {
    roadNumber: {
      id: 'roadNumber',
      label: m.road_number(),
      value: unit.road_number || null,
      edit: context.editable
        ? {
            kind: 'text',
            value: unit.road_number ?? '',
            onSave: (value) =>
              orReject(editor.saveIdentification(unit.id, 'roadNumber', value.trim(), unit))
          }
        : undefined
    },
    series: seriesField(),
    type: typeField(),
    serviceLevel,
    length: {
      id: 'length',
      label: m.rolling_stock_field_length(),
      value: unit.length_mm !== null ? regionalManager.formatLength(unit.length_mm) : null,
      edit: whenEditable({
        kind: 'text',
        value: regionalManager.lengthInput(unit.length_mm),
        hint: lengthInputHint(),
        onSave: (value) => orReject(editor.saveLength(unit.id, value))
      })
    },
    main,
    recorded: recorded.filter((field) => field.value !== null)
  };
}
