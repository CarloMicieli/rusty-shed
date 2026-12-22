import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('$lib/bindings', () => ({
  commands: {}
}));

vi.mock('$lib/paraglide/runtime.js', async (importOriginal) => ({
  ...((await importOriginal()) as Record<string, unknown>),
  getLocale: () => 'en'
}));

vi.mock('$lib/paraglide/messages.js', async (importOriginal) => ({
  ...((await importOriginal()) as Record<string, unknown>),
  constants_rolling_stock_categories_locomotive: () => 'Locomotive',
  constants_rolling_stock_categories_freight_car: () => 'Freight Car',
  constants_rolling_stock_categories_passenger_car: () => 'Passenger Car',
  constants_rolling_stock_categories_electric_multiple_unit: () => 'Electric Multiple Unit',
  constants_rolling_stock_categories_railcar: () => 'Railcar',
  constants_locomotive_types_steam_locomotive: () => 'Steam Locomotive',
  constants_locomotive_types_diesel_locomotive: () => 'Diesel Locomotive',
  constants_locomotive_types_electric_locomotive: () => 'Electric Locomotive',
  rolling_stock_edit_specs_button: () => 'Edit Specs',
  rolling_stock_delete_button: () => 'Delete rolling stock',
  rolling_stock_delete_confirm_title: () => 'Delete rolling stock?',
  rolling_stock_delete_confirm_message: () =>
    'Are you sure you want to delete this rolling stock? This action cannot be undone.',
  rolling_stock_delete_loading: () => 'Deleting...',
  common_cancel: () => 'Cancel',
  common_delete: () => 'Delete',
  road_number: () => 'Road Number',
  edit_field_placeholder_empty: () => 'Click to add...',
  edit_save_error: () => 'Failed to save.',
  badge_picker_close: () => 'Close'
}));

import RollingStockListItemHeader from '../components/RollingStockListItemHeader.svelte';
import type { RollingStock } from '$lib/types/railway-model';

const mockUnit: RollingStock = {
  id: 'rs-1',
  ownedRollingStockId: 'owned-rs-1',
  currentCouplerId: null,
  railway_model_id: 1,
  railway_company: 'FS',
  country_code: 'IT',
  series_code: 'trn:rolling-stock:rs-1',
  series_name: 'E.645',
  rolling_stock_type: null,
  category: 'LOCOMOTIVE',
  subcategory: 'ELECTRIC_LOCOMOTIVE',
  road_number: 'E.645 018',
  depot: null,
  livery: null,
  length_mm: null,
  control_type: null,
  dcc_interface: null,
  coupling_type: null,
  close_couplers: null,
  digital_shunting: null
};

const defaultProps = {
  unit: mockUnit,
  editable: false,
  formState: undefined,
  specLoaded: false,
  onSaveRoadNumber: vi.fn().mockResolvedValue(undefined),
  onSaveCategory: vi.fn().mockResolvedValue(undefined),
  onSaveSubcategory: vi.fn().mockResolvedValue(undefined),
  onEditSpecs: vi.fn(),
  onDelete: vi.fn().mockResolvedValue(undefined)
};

describe('RollingStockListItemHeader', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  describe('Identity column', () => {
    it('renders road number from unit', () => {
      render(RollingStockListItemHeader, { props: defaultProps });
      expect(screen.getByText('E.645 018')).toBeInTheDocument();
    });

    it('renders railway company from unit', () => {
      render(RollingStockListItemHeader, { props: defaultProps });
      expect(screen.getByText('FS')).toBeInTheDocument();
    });

    it('renders em-dash when road number is null', () => {
      render(RollingStockListItemHeader, {
        props: { ...defaultProps, unit: { ...mockUnit, road_number: null } }
      });
      expect(screen.getByText('—')).toBeInTheDocument();
    });

    it('does not render railway company span when null', () => {
      render(RollingStockListItemHeader, {
        props: { ...defaultProps, unit: { ...mockUnit, railway_company: null } }
      });
      expect(screen.queryByText('FS')).not.toBeInTheDocument();
    });
  });

  describe('Classification column', () => {
    it('renders category label', () => {
      render(RollingStockListItemHeader, { props: defaultProps });
      expect(screen.getByText(/Locomotive/)).toBeInTheDocument();
    });

    it('renders subcategory label when present', () => {
      render(RollingStockListItemHeader, { props: defaultProps });
      expect(screen.getByText(/Electric Locomotive/)).toBeInTheDocument();
    });

    it('renders em-dash when category is null', () => {
      render(RollingStockListItemHeader, {
        props: { ...defaultProps, unit: { ...mockUnit, category: null, subcategory: null } }
      });
      expect(screen.getByText('—')).toBeInTheDocument();
    });
  });

  describe('Edit Specs button', () => {
    it('is visible when editable is true', () => {
      render(RollingStockListItemHeader, { props: { ...defaultProps, editable: true } });
      expect(screen.getByRole('button', { name: /Edit Specs/i })).toBeInTheDocument();
    });

    it('is hidden when editable is false', () => {
      render(RollingStockListItemHeader, { props: defaultProps });
      expect(screen.queryByRole('button', { name: /Edit Specs/i })).not.toBeInTheDocument();
    });

    it('calls onEditSpecs when clicked', async () => {
      const onEditSpecs = vi.fn();
      render(RollingStockListItemHeader, {
        props: { ...defaultProps, editable: true, onEditSpecs }
      });
      await fireEvent.click(screen.getByRole('button', { name: /Edit Specs/i }));
      expect(onEditSpecs).toHaveBeenCalledOnce();
    });
  });

  describe('Delete action', () => {
    it('is visible when editable is true', () => {
      render(RollingStockListItemHeader, { props: { ...defaultProps, editable: true } });
      expect(screen.getByRole('button', { name: /Delete rolling stock/i })).toBeInTheDocument();
    });

    it('calls onDelete when confirmed in dialog', async () => {
      const onDelete = vi.fn().mockResolvedValue(undefined);
      render(RollingStockListItemHeader, {
        props: { ...defaultProps, editable: true, onDelete }
      });

      await fireEvent.click(screen.getByRole('button', { name: /Delete rolling stock/i }));
      await fireEvent.click(screen.getByRole('button', { name: /^Delete$/i }));

      expect(onDelete).toHaveBeenCalledWith('rs-1');
    });
  });

  describe('Series', () => {
    it('shows the series code and the series of a locomotive together', () => {
      render(RollingStockListItemHeader, {
        props: {
          ...defaultProps,
          unit: { ...mockUnit, series_code: 'E.645', series_name: 'II serie' }
        }
      });
      expect(screen.getByText('E.645 · II serie')).toBeInTheDocument();
    });

    it('leaves the series of a car to its details', () => {
      render(RollingStockListItemHeader, {
        props: {
          ...defaultProps,
          unit: { ...mockUnit, category: 'PASSENGER_CAR', series_code: 'Bz 45.000' }
        }
      });
      expect(screen.queryByText(/Bz 45.000/)).not.toBeInTheDocument();
    });
  });

  it('lists the summary facts it is given', () => {
    render(RollingStockListItemHeader, {
      props: { ...defaultProps, summary: ['2nd class', '210 mm'] }
    });
    expect(screen.getByText('2nd class')).toBeInTheDocument();
    expect(screen.getByText('210 mm')).toBeInTheDocument();
  });
});
