<script lang="ts">
  import CalendarDays from '@lucide/svelte/icons/calendar-days';
  import CircuitBoard from '@lucide/svelte/icons/circuit-board';
  import Cpu from '@lucide/svelte/icons/cpu';
  import History from '@lucide/svelte/icons/history';
  import MoveHorizontal from '@lucide/svelte/icons/move-horizontal';
  import PackageCheck from '@lucide/svelte/icons/package-check';
  import Ruler from '@lucide/svelte/icons/ruler';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import Zap from '@lucide/svelte/icons/zap';
  import type { Component } from 'svelte';
  import {
    commands,
    type AvailabilityStatus,
    type Category,
    type PowerMethod,
    type Scale
  } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import type { RailwayModel } from '#lib/types/railway-model.ts';
  import {
    POWER_METHODS,
    SCALE_DISPLAY_MAP,
    SCALES,
    powerMethodLabel
  } from '#lib/utils/enum-options.ts';
  import { formatDeliveryDate, parseDeliveryDate } from '#lib/utils/user-input.ts';
  import type { RollingStockEditor, SpecField } from '../useRollingStockEditor.svelte';
  import { getControlOptions, getDccInterfaceOptions } from './constants';
  import type { LabelledOption } from '#lib/features/prototypes/utils/vehicle-options.ts';
  import type { Field, FieldEdit } from './fields';
  import {
    largestMinimumRadius,
    modelLength,
    poweredUnits,
    sharedFacts
  } from './rolling-stock-summary';
  import SpecTile from './SpecTile.svelte';
  import { labelOf, lengthInputHint, withEmptyLabel } from './unit-fields';

  interface Props {
    model: RailwayModel;
    editable: boolean;
    editor: RollingStockEditor;
    onModelUpdated?: () => Promise<void> | void;
  }

  const { model, editable, editor, onModelUpdated }: Props = $props();

  interface Tile {
    field: Field;
    icon?: Component<{ class?: string }>;
    symbol?: string;
    explanation: string;
  }

  const ERAS = [
    'I',
    'II',
    'IIa',
    'IIb',
    'IIc',
    'III',
    'IIIa',
    'IIIb',
    'IV',
    'IVa',
    'IVb',
    'V',
    'Va',
    'Vb',
    'Vc',
    'VI'
  ];

  const units = $derived(model.rolling_stock);
  const powered = $derived(poweredUnits(units));
  const shared = $derived(sharedFacts(units));

  const eraLabel = (era: string) => `${m.railway_model_field_era()} ${era}`;

  const categoryOptions: LabelledOption[] = $derived([
    { id: 'LOCOMOTIVES', label: m.category_value_locomotives() },
    { id: 'TRAIN_SETS', label: m.category_value_train_sets() },
    { id: 'STARTER_SETS', label: m.category_value_starter_sets() },
    { id: 'FREIGHT_CARS', label: m.category_value_freight_cars() },
    { id: 'PASSENGER_CARS', label: m.category_value_passenger_cars() },
    { id: 'ELECTRIC_MULTIPLE_UNITS', label: m.category_value_electric_multiple_units() },
    { id: 'RAILCARS', label: m.category_value_railcars() }
  ]);

  const availabilityOptions: LabelledOption[] = $derived([
    { id: 'ANNOUNCED', label: m.constants_availability_status_announced() },
    { id: 'AVAILABLE', label: m.constants_availability_status_available() },
    { id: 'CANCELLED', label: m.constants_availability_status_cancelled() },
    { id: 'DISCONTINUED', label: m.constants_availability_status_discontinued() }
  ]);

  interface Classification {
    scale?: Scale;
    epoch?: string;
    category?: Category;
    powerMethod?: PowerMethod;
    availabilityStatus?: AvailabilityStatus;
  }

  async function saveClassification(change: Classification) {
    await commands.updateRailwayModelClassification({
      railwayModelId: model.id,
      scale: null,
      epoch: null,
      category: null,
      powerMethod: null,
      availabilityStatus: null,
      ...change
    });
    await onModelUpdated?.();
  }

  async function saveDeliveryDate(text: string) {
    await commands.updateRailwayModelDeliveryDate({
      railwayModelId: model.id,
      deliveryDate: parseDeliveryDate(text) || null
    });
    await onModelUpdated?.();
  }

  async function saveTotalLength(text: string, shown: number | null) {
    await commands.updateRailwayModelTotalLength({
      railwayModelId: model.id,
      totalLengthMillimeters: regionalManager.parseLength(text, shown)
    });
    await onModelUpdated?.();
  }

  function choice(
    id: string,
    label: string,
    value: string | null,
    options: LabelledOption[],
    onSelect: (id: string) => Promise<void>,
    display?: (id: string) => string
  ): Field {
    return {
      id,
      label,
      value: value ? (display?.(value) ?? labelOf(options, value)) : null,
      edit: editable ? { kind: 'pick', value: value ?? '', options, display, onSelect } : undefined
    };
  }

  /** Several units change together, which is said before it happens */
  const noteFor = (count: number) => (count > 1 ? m.spec_applies_to_all({ count }) : undefined);

  function unitsEdit(ids: string[], edit: FieldEdit): FieldEdit | undefined {
    return editable && ids.every((id) => editor.specLoaded.has(id)) ? edit : undefined;
  }

  function poweredChoice(
    id: SpecField,
    label: string,
    value: string | null,
    options: LabelledOption[]
  ): Field {
    const ids = powered.map((unit) => unit.id);
    return {
      id,
      label,
      value: labelOf(options, value),
      edit: unitsEdit(ids, {
        kind: 'pick',
        value: value ?? '',
        options: withEmptyLabel(options),
        note: noteFor(ids.length),
        onSelect: (choiceId) => editor.saveSpec(ids, id, choiceId)
      })
    };
  }

  const lengthTile = $derived.by((): Tile => {
    const { value, source } = modelLength(model);
    const isUnit = source === 'unit';
    const explanations = {
      unit: m.spec_length_explanation(),
      recorded: m.spec_total_length_recorded(),
      sum: value === null ? m.spec_total_length_unknown() : m.spec_total_length_sum()
    };
    return {
      field: {
        id: 'length',
        label: isUnit ? m.rolling_stock_field_length() : m.spec_total_length(),
        value: value !== null ? regionalManager.formatLength(value) : null,
        edit: isUnit
          ? unitsEdit([units[0].id], {
              kind: 'text',
              value: regionalManager.lengthInput(value),
              hint: lengthInputHint(),
              onSave: (text) => editor.saveLength(units[0].id, text)
            })
          : editable
            ? {
                kind: 'text',
                // A sum is not a draft for what the maker states
                value: source === 'recorded' ? regionalManager.lengthInput(value) : '',
                hint:
                  regionalManager.unitSystem === 'Imperial'
                    ? m.spec_total_length_input_hint_inches()
                    : m.spec_total_length_input_hint(),
                onSave: (text) => saveTotalLength(text, value)
              }
            : undefined
      },
      icon: MoveHorizontal,
      explanation: explanations[source]
    };
  });

  const radiusTile = $derived.by((): Tile => {
    const radius = largestMinimumRadius(units);
    const ids = units.map((unit) => unit.id);
    return {
      field: {
        id: 'minimumRadius',
        label: m.vehicle_minimum_radius(),
        value: radius !== null ? regionalManager.formatLength(radius) : null,
        edit: unitsEdit(ids, {
          kind: 'text',
          value: regionalManager.lengthInput(radius),
          hint: [lengthInputHint(), noteFor(ids.length)].filter(Boolean).join(' '),
          onSave: async (text) => {
            const millimeters = regionalManager.parseLength(text, radius);
            await editor.saveSpec(ids, 'minimumRadius', millimeters ? String(millimeters) : '');
          }
        })
      },
      symbol: 'R ≥',
      explanation:
        units.length > 1 ? m.spec_minimum_radius_set() : m.spec_minimum_radius_explanation()
    };
  });

  const tiles = $derived.by((): Tile[] => {
    const power = model.power_method as PowerMethod | null;
    const list: Tile[] = [
      {
        field: choice(
          'scale',
          m.railway_model_field_scale(),
          model.scale,
          SCALES.map((id) => ({ id, label: SCALE_DISPLAY_MAP[id] })),
          (id) => saveClassification({ scale: id as Scale }),
          (id) => id
        ),
        icon: Ruler,
        explanation: m.spec_scale_explanation()
      },
      {
        field: choice(
          'era',
          m.railway_model_field_era(),
          model.era,
          ERAS.map((id) => ({ id, label: eraLabel(id) })),
          (id) => saveClassification({ epoch: id }),
          eraLabel
        ),
        icon: History,
        explanation: m.spec_era_explanation()
      },
      {
        field: choice(
          'power',
          m.form_new_model_power_method(),
          power,
          POWER_METHODS.map((id) => ({ id, label: powerMethodLabel(id) })),
          (id) => saveClassification({ powerMethod: id as PowerMethod })
        ),
        icon: power === 'TRIX_EXPRESS' ? Zap : undefined,
        symbol: power === 'DC' ? '=' : power === 'AC' ? '~' : undefined,
        explanation: m.spec_power_explanation()
      },
      {
        field: choice(
          'category',
          m.railway_model_field_category(),
          model.category,
          categoryOptions,
          (id) => saveClassification({ category: id as Category })
        ),
        icon: TrainFront,
        explanation: m.spec_category_explanation()
      }
    ];
    if (shared.control) {
      const control = powered[0].control_type;
      list.push({
        field: poweredChoice('control', m.control_type(), control, getControlOptions()),
        icon: control === 'DCC_SOUND' ? Volume2 : Cpu,
        explanation: m.spec_control_explanation()
      });
    }
    if (shared.dccInterface) {
      list.push({
        field: poweredChoice(
          'dccInterface',
          m.dcc_interface(),
          powered[0].dcc_interface,
          getDccInterfaceOptions()
        ),
        icon: CircuitBoard,
        explanation: m.spec_dcc_interface_explanation()
      });
    }
    if (units.length > 0) list.push(lengthTile, radiusTile);
    list.push({
      field: {
        id: 'deliveryDate',
        label: m.railway_model_field_delivery_date(),
        value: model.delivery_date ? formatDeliveryDate(model.delivery_date) : null,
        edit: editable
          ? {
              kind: 'text',
              value: model.delivery_date ?? '',
              hint: m.spec_delivery_date_formats(),
              onSave: saveDeliveryDate
            }
          : undefined
      },
      icon: CalendarDays,
      explanation: m.spec_delivery_date_explanation()
    });
    if (model.availability_status) {
      list.push({
        field: choice(
          'availability',
          m.form_new_model_availability_status(),
          model.availability_status,
          availabilityOptions,
          (id) => saveClassification({ availabilityStatus: id as AvailabilityStatus })
        ),
        icon: PackageCheck,
        explanation: m.spec_availability_explanation()
      });
    }
    // What is missing is only worth a mention to who can add it
    return editable ? list : list.filter(({ field }) => field.value !== null);
  });
</script>

<div data-testid="specs" class="flex flex-wrap items-start gap-2">
  {#each tiles as tile (tile.field.id)}
    <SpecTile {...tile} />
  {/each}
</div>
