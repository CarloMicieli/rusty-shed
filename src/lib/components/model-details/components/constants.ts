import type { LabelledOption } from '#lib/features/prototypes/utils/vehicle-options.ts';
import * as m from '#lib/paraglide/messages.js';

// The labels are translated, so these lists are functions: a constant would keep the language
// that was active when the module was first loaded.

export function getControlOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'DCC_READY', label: m.model_detail_control_dcc_ready() },
    { id: 'DCC_FITTED', label: m.model_detail_control_dcc_fitted() },
    { id: 'DCC_SOUND', label: m.model_detail_control_dcc_sound() },
    { id: 'NO_DCC', label: m.model_detail_control_analogue() }
  ];
}

export function getDccInterfaceOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'NEM_651', label: 'NEM 651' },
    { id: 'NEM_652', label: 'NEM 652' },
    { id: 'NEM_654', label: 'NEM 654' },
    { id: 'PLUX_8', label: 'PluX 8' },
    { id: 'PLUX_12', label: 'PluX 12' },
    { id: 'PLUX_16', label: 'PluX 16' },
    { id: 'PLUX_22', label: 'PluX 22' },
    { id: 'NEXT_18', label: 'Next18' },
    { id: 'NEXT_18_S', label: 'Next18-S' },
    { id: 'MTC_21', label: 'MTC 21' },
    { id: 'WIRES', label: m.model_detail_coupler_wires() }
  ];
}

export function getCouplingSocketOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'NONE', label: m.model_detail_coupler_none() },
    { id: 'NEM_355', label: 'NEM 355' },
    { id: 'NEM_356', label: 'NEM 356' },
    { id: 'NEM_357', label: 'NEM 357' },
    { id: 'NEM_359', label: 'NEM 359' },
    { id: 'NEM_360', label: 'NEM 360' },
    { id: 'NEM_362', label: 'NEM 362' },
    { id: 'NEM_365', label: 'NEM 365' }
  ];
}
