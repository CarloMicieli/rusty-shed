import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import RollingStockUnitSpecsGrid from '../components/RollingStockUnitSpecsGrid.svelte';
import { prototypeLibrary } from '$lib/features/prototypes';
import { makeLivery } from '../../../../__tests__/lib/features/prototypes/fixtures';
import type { RollingStock } from '$lib/types/railway-model';

const unit: RollingStock = {
  id: 'rs-1',
  ownedRollingStockId: 'owned-1',
  currentCouplerId: null,
  railway_model_id: 0,
  railway_company: 'FS',
  country_code: 'IT',
  series_code: 'E.444',
  series_name: 'II serie',
  rolling_stock_type: 'Locomotive',
  category: 'LOCOMOTIVE',
  subcategory: 'ELECTRIC_LOCOMOTIVE',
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
  railwayCompanyId: 'trn:railway-company:fs',
  prototypeId: 'trn:prototype:fs-e444',
  liveryId: null,
  roadNumber: 'E.444.005',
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
  category: 'LOCOMOTIVE' as const,
  subcategory: 'ELECTRIC_LOCOMOTIVE',
  serviceLevel: null,
  ownValues: { rollingStockType: null, serviceLevel: null, friendlyName: null }
};

const save = vi.fn().mockResolvedValue(undefined);
const props = {
  unit,
  installed: { dccAddress: 44, decoder: 'ESU 58419', coupler: null },
  editable: true,
  formState,
  specLoaded: true,
  onSaveIdentification: save,
  onSaveSpec: save,
  onSaveBoolSpec: save,
  onSaveLength: save,
  onSavePrototypeChanges: save
};

describe('RollingStockUnitSpecsGrid', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    prototypeLibrary.liveries = [
      makeLivery(),
      makeLivery({ id: 'db-red', railwayCompanyId: 'db', name: 'Purpurrot' })
    ];
  });

  it('leaves out what is not recorded and says how much that is', () => {
    render(RollingStockUnitSpecsGrid, { props });

    expect(screen.getByText('360 mm')).toBeInTheDocument();
    expect(screen.getByText('Metal die-cast')).toBeInTheDocument();
    expect(screen.queryByText('Body Material')).toBeNull();
    expect(screen.queryByText('Not recorded')).toBeNull();
    // Livery, depot, digital shunting, body, lighting, interior lights and buffers
    expect(screen.getByRole('button', { name: 'Show empty fields (7)' })).toBeInTheDocument();
  });

  it('reveals the empty fields on request, ready to be filled in', async () => {
    render(RollingStockUnitSpecsGrid, { props });
    await fireEvent.click(screen.getByRole('button', { name: 'Show empty fields (7)' }));

    expect(screen.getAllByText('Not recorded')).toHaveLength(7);
    const livery = screen.getByText('Livery').nextElementSibling as HTMLElement;
    await fireEvent.click(livery.querySelector('[role="button"]')!);
    // Only the liveries of the company of the vehicle
    expect(screen.queryByRole('option', { name: 'Purpurrot' })).toBeNull();
    await fireEvent.click(screen.getByRole('option', { name: 'Brown / isabella' }));
    expect(save).toHaveBeenCalledWith({ liveryId: 'trn:livery:fs-castano-isabella' });

    await fireEvent.click(screen.getByRole('button', { name: 'Hide empty fields' }));
    expect(screen.queryByText('Body Material')).toBeNull();
  });

  it('shows the series of the prototype without editing it', () => {
    render(RollingStockUnitSpecsGrid, { props });

    const series = screen.getByText('Series').nextElementSibling as HTMLElement;
    expect(series).toHaveTextContent('II serie');
    expect(series.querySelector('button')).toBeNull();
  });

  it('goes back to the class of the prototype', async () => {
    render(RollingStockUnitSpecsGrid, {
      props: {
        ...props,
        formState: {
          ...formState,
          category: 'PASSENGER_CAR' as const,
          serviceLevel: 'FIRST' as const
        }
      }
    });

    const level = screen.getByText('Service Level').nextElementSibling as HTMLElement;
    await fireEvent.click(level.querySelector('[role="button"]')!);
    await fireEvent.click(screen.getByRole('option', { name: 'As the prototype' }));
    expect(save).toHaveBeenCalledWith({ serviceLevel: null });
  });

  it('shows what is known as plain text until the specs are loaded', () => {
    render(RollingStockUnitSpecsGrid, {
      props: { ...props, formState: undefined, specLoaded: false }
    });

    expect(screen.getByText('E.444')).toBeInTheDocument();
    expect(screen.getByText('MTC 21')).toBeInTheDocument();
    expect(screen.queryByRole('button')).toBeNull();
  });

  it('shows fitted parts only when there are any', () => {
    render(RollingStockUnitSpecsGrid, { props });

    expect(screen.getByText('44')).toBeInTheDocument();
    expect(screen.getByText('ESU 58419')).toBeInTheDocument();
    expect(screen.queryByText('Fitted coupler')).toBeNull();
  });

  it('hides what a car without a motor never has', () => {
    render(RollingStockUnitSpecsGrid, {
      props: {
        ...props,
        installed: { dccAddress: null, decoder: null, coupler: null },
        formState: { ...formState, category: 'FREIGHT_CAR' as const }
      }
    });

    expect(screen.queryByText('Control Type')).toBeNull();
    expect(screen.queryByText('DCC Interface')).toBeNull();
    expect(screen.queryByText('Flywheel')).toBeNull();
    expect(screen.queryByText('DCC Address')).toBeNull();
  });
});
