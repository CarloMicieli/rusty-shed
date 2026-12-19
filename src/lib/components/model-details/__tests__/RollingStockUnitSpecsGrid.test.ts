import { cleanup, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import RollingStockUnitSpecsGrid from '../components/RollingStockUnitSpecsGrid.svelte';
import type { RollingStock } from '$lib/types/railway-model';

const unit: RollingStock = {
  id: 'rs-1',
  ownedRollingStockId: 'owned-1',
  currentCouplerId: null,
  railway_model_id: 0,
  railway_company: 'FS',
  country_code: 'IT',
  series_code: 'E.444',
  series_name: null,
  rolling_stock_type: 'Locomotive',
  category: 'ELECTRIC_LOCOMOTIVE',
  subcategory: null,
  road_number: 'E.444.005',
  depot: null,
  livery: null,
  length_mm: 195,
  control_type: 'DCC_FITTED',
  dcc_interface: 'MTC_21',
  coupling_type: 'NEM_362',
  close_couplers: true,
  digital_shunting: null
};

const formState = {
  seriesCode: 'E.444',
  roadNumber: 'E.444.005',
  friendlyName: '',
  livery: '',
  depot: '',
  control: 'DCC_FITTED',
  dccInterface: 'MTC_21',
  couplingSocket: 'NEM_362',
  closeCouplers: true,
  digitalShunting: null,
  flywheelFitted: true,
  sprungBuffers: null,
  bodyShell: '',
  chassis: 'METAL_DIE_CAST',
  interiorLights: '',
  lights: '',
  minimumRadius: '360',
  category: 'LOCOMOTIVE',
  subcategory: 'ELECTRIC_LOCOMOTIVE',
  serviceLevel: null,
  subcategoryFlashed: false
};

const save = vi.fn().mockResolvedValue(undefined);
const props = {
  unit,
  installed: { dccAddress: 44, decoder: 'ESU 58419', coupler: null },
  editable: true,
  formState,
  specLoaded: true,
  controlOptions: [{ id: 'DCC_FITTED', label: 'DCC Fitted' }],
  dccInterfaceOptions: [{ id: 'MTC_21', label: 'MTC 21' }],
  couplingSocketOptions: [{ id: 'NEM_362', label: 'NEM 362' }],
  onSaveIdentification: save,
  onSaveSpec: save,
  onSaveBoolSpec: save,
  onSaveLength: save,
  onSaveServiceLevel: save
};

describe('RollingStockUnitSpecsGrid', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  it('keeps the technical details closed behind a count of what is recorded', () => {
    render(RollingStockUnitSpecsGrid, { props });

    const details = screen.getByText('Technical details').closest('details');
    expect(details?.open).toBe(false);
    // Interface, socket, close couplers, chassis, flywheel and radius
    expect(screen.getByText('6 of 11 recorded')).toBeInTheDocument();
    expect(screen.getByText('DCC Address').closest('details')).toBeNull();
    expect(screen.getByText('44')).toBeInTheDocument();
  });

  it('lists every spec it counts and marks the empty ones', () => {
    render(RollingStockUnitSpecsGrid, { props });

    const details = screen.getByText('Technical details').closest('details');
    expect(details?.querySelectorAll('dt')).toHaveLength(11);
    expect(screen.getByText('360 mm')).toBeInTheDocument();
    expect(screen.getByText('Metal die-cast')).toBeInTheDocument();
    expect(screen.getByText('Body Material').nextElementSibling).toHaveTextContent('Not recorded');
  });

  it('shows fitted parts with the main facts, only when there are any', () => {
    render(RollingStockUnitSpecsGrid, { props });

    expect(screen.getByText('ESU 58419').closest('details')).toBeNull();
    expect(screen.queryByText('Fitted coupler')).toBeNull();
  });

  it('hides what a car without a motor never has', () => {
    render(RollingStockUnitSpecsGrid, {
      props: {
        ...props,
        installed: { dccAddress: null, decoder: null, coupler: null },
        formState: { ...formState, category: 'FREIGHT_CAR' }
      }
    });

    expect(screen.queryByText('Control Type')).toBeNull();
    expect(screen.queryByText('DCC Interface')).toBeNull();
    expect(screen.queryByText('Flywheel')).toBeNull();
    expect(screen.queryByText('DCC Address')).toBeNull();
  });
});
