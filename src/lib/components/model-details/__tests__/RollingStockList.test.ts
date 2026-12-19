import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/svelte';

// Mock bindings to prevent onMount API calls in RollingStockCreateDrawer
vi.mock('$lib/bindings', () => ({
  commands: {
    getRailwayCompanies: vi.fn().mockResolvedValue({ status: 'ok', data: [] }),
    getCouplerTypes: vi.fn().mockResolvedValue({ status: 'ok', data: [] }),
    updateRollingStockIdentification: vi.fn().mockResolvedValue({ status: 'ok', data: null }),
    updateRollingStockRailwayCompany: vi.fn().mockResolvedValue({ status: 'ok', data: null }),
    updateRollingStockDcc: vi.fn().mockResolvedValue({ status: 'ok', data: null })
  }
}));

// Mock paraglide messages
vi.mock('$lib/paraglide/messages.js', () => ({
  constants_rolling_stock_categories_locomotive: () => 'Locomotive',
  constants_rolling_stock_categories_freight_car: () => 'Freight Car',
  constants_rolling_stock_categories_passenger_car: () => 'Passenger Car',
  constants_rolling_stock_categories_electric_multiple_unit: () => 'Electric Multiple Unit',
  constants_rolling_stock_categories_railcar: () => 'Railcar',
  constants_locomotive_types_steam_locomotive: () => 'Steam Locomotive',
  constants_locomotive_types_diesel_locomotive: () => 'Diesel Locomotive',
  constants_locomotive_types_electric_locomotive: () => 'Electric Locomotive',
  model_detail_control: () => 'Control',
  model_detail_interface: () => 'Interface',
  model_detail_length: () => 'Length',
  model_detail_chassis_plastic: () => 'Plastic',
  model_detail_chassis_metal_die_cast: () => 'Metal die-cast',
  model_detail_control_dcc_ready: () => 'DCC Ready',
  model_detail_control_dcc_fitted: () => 'DCC Fitted',
  model_detail_control_dcc_sound: () => 'DCC Sound',
  model_detail_control_analogue: () => 'Analogue (No DCC)',
  model_detail_coupler_none: () => 'None',
  model_detail_coupler_wires: () => 'Wires',
  model_no_rolling_stock: () => 'No rolling stock units found for this model.',
  model_rolling_stock_unknown_series: () => 'Unknown',
  model_rolling_stock_na: () => 'N/A',
  model_rolling_stock_field_series: () => 'Series',
  model_rolling_stock_field_road_number: () => 'Road Number',
  model_rolling_stock_field_livery: () => 'Livery',
  model_rolling_stock_field_company: () => 'Company',
  model_rolling_stock_field_control: () => 'Control',
  model_rolling_stock_field_digital_setup: () => 'Digital Setup',
  model_rolling_stock_digital_interface: () => 'Interface',
  model_rolling_stock_digital_address: () => 'Address',
  model_rolling_stock_digital_decoder_id: () => 'Decoder ID',
  rolling_stock_add_cta: () => 'Add Rolling Stock',
  rolling_stock_add_more: () => '+ Add Rolling Stock',
  rolling_stock_field_depot: () => 'Depot',
  rolling_stock_field_length: () => 'Length',
  rolling_stock_field_dcc_interface: () => 'DCC Interface',
  rolling_stock_edit_specs_button: () => 'Edit Specs',
  edit_field_placeholder_empty: () => 'Click to add...',
  edit_save_error: () => 'Failed to save.',
  badge_picker_close: () => 'Close',
  error_required: () => 'Required'
}));

import RollingStockList from '../RollingStockList.svelte';
import type { OwnedRollingStockView } from '$lib/bindings';

describe('RollingStockList', () => {
  const mockRollingStocks = [
    {
      id: 'rs-1',
      rollingStockId: 'trn:rolling-stock:rs-1',
      series: '218',
      roadNumber: '218 217-8',
      livery: 'DB Red',
      railwayCompanyName: 'Deutsche Bahn',
      control: 'Digital',
      notes: null,
      digital: null,
      depot: null
    },
    {
      id: 'rs-2',
      rollingStockId: 'trn:rolling-stock:rs-2',
      series: '103',
      roadNumber: '103 113-6',
      livery: 'DB Blue',
      railwayCompanyName: 'Deutsche Bahn',
      control: 'Analog',
      notes: null,
      digital: null,
      depot: null
    }
  ] as unknown as OwnedRollingStockView[];

  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('Rendering with Data', () => {
    it('should render all rolling stock cards when provided', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      // Railway company and road numbers are rendered in RollingStockCard headers
      expect(screen.getAllByText('Deutsche Bahn').length).toBe(2);
      expect(screen.getByText('218 217-8')).toBeInTheDocument();
      expect(screen.getByText('103 113-6')).toBeInTheDocument();
    });

    it('should render cards in order', () => {
      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      // Verify both cards are rendered with their data
      const cardContainer = container.querySelector('.space-y-4');
      expect(cardContainer?.children.length).toBe(2);
    });

    it('should apply spacing between cards', () => {
      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      const cardContainer = container.querySelector('.space-y-4');
      expect(cardContainer).toBeInTheDocument();
    });
  });

  describe('Empty State', () => {
    it('should render plain message when rollingStocks is undefined and not editable', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: undefined
        }
      });

      expect(screen.getByText('No rolling stock units found for this model.')).toBeInTheDocument();
    });

    it('should render plain message when rollingStocks is empty array and not editable', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: []
        }
      });

      expect(screen.getByText('No rolling stock units found for this model.')).toBeInTheDocument();
    });

    it('should render CTA button when rollingStocks is undefined and editable', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: undefined,
          editable: true
        }
      });

      expect(screen.getByRole('button', { name: 'Add Rolling Stock' })).toBeInTheDocument();
      expect(
        screen.queryByText('No rolling stock units found for this model.')
      ).not.toBeInTheDocument();
    });

    it('should render CTA button when rollingStocks is empty array and editable', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: [],
          editable: true
        }
      });

      expect(screen.getByRole('button', { name: 'Add Rolling Stock' })).toBeInTheDocument();
      expect(
        screen.queryByText('No rolling stock units found for this model.')
      ).not.toBeInTheDocument();
    });

    it('should render empty state with proper styling', () => {
      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: []
        }
      });

      const emptyState = container.querySelector('.border-dashed');
      expect(emptyState).toBeInTheDocument();
      expect(emptyState?.className).toContain('rounded-lg');
      expect(emptyState?.className).toContain('border');
      expect(emptyState?.className).toContain('p-8');
      expect(emptyState?.className).toContain('text-center');
    });

    it('should apply muted foreground to empty message in non-editable mode', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: []
        }
      });

      const message = screen.getByText('No rolling stock units found for this model.');
      expect(message.className).toContain('text-muted-foreground');
    });
  });

  describe('Add Rolling Stock Button', () => {
    it('should show "+ Add Rolling Stock" button when populated and editable', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks,
          editable: true
        }
      });

      expect(screen.getByRole('button', { name: '+ Add Rolling Stock' })).toBeInTheDocument();
    });

    it('should not show "+ Add Rolling Stock" button when populated and non-editable', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks,
          editable: false
        }
      });

      expect(screen.queryByRole('button', { name: '+ Add Rolling Stock' })).not.toBeInTheDocument();
    });

    it('should not show "+ Add Rolling Stock" button when editable is not set', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      expect(screen.queryByRole('button', { name: '+ Add Rolling Stock' })).not.toBeInTheDocument();
    });
  });

  describe('Single Item', () => {
    it('should render correctly with one rolling stock', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: [mockRollingStocks[0]]
        }
      });

      expect(screen.getByText('Deutsche Bahn')).toBeInTheDocument();
      expect(screen.getByText('218 217-8')).toBeInTheDocument();
      expect(screen.queryByText('103')).not.toBeInTheDocument();
    });
  });

  describe('Key Management', () => {
    it('should use unique keys for each card', () => {
      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      // Each card should be rendered - check container has 2 children
      const cardContainer = container.querySelector('.space-y-4');
      expect(cardContainer?.children.length).toBe(2);
    });
  });

  describe('Accessibility', () => {
    it('should render semantic list structure', () => {
      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      const listContainer = container.querySelector('.space-y-4');
      expect(listContainer).toBeInTheDocument();
    });

    it('should have readable empty state', () => {
      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: []
        }
      });

      const emptyMessage = screen.getByText('No rolling stock units found for this model.');
      expect(emptyMessage).toBeVisible();
    });
  });

  describe('Responsive Design', () => {
    it('should apply responsive spacing', () => {
      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: mockRollingStocks
        }
      });

      const cardContainer = container.querySelector('.space-y-4');
      expect(cardContainer).toBeInTheDocument();
    });
  });

  describe('Edge Cases', () => {
    it('should handle null values in rolling stock data', () => {
      const stockWithNulls = {
        id: 'rs-3',
        rollingStockId: 'trn:rolling-stock:rs-3',
        series: null,
        roadNumber: null,
        livery: null,
        railwayCompanyName: null,
        control: null,
        notes: null,
        digital: null,
        depot: null
      } as unknown as OwnedRollingStockView;

      render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: [stockWithNulls]
        }
      });

      // Should still render the card (RollingStockCard shows "—" for missing values)
      const dashes = screen.getAllByText('—');
      expect(dashes.length).toBeGreaterThan(0);
    });

    it('should handle large number of rolling stocks', () => {
      const manyStocks = Array.from({ length: 50 }, (_, i) => ({
        id: `rs-${i}`,
        rollingStockId: `trn:rolling-stock:rs-${i}`,
        series: `${100 + i}`,
        roadNumber: `${100 + i} 000-0`,
        livery: 'Test',
        railwayCompanyName: 'Test Company',
        control: 'Digital',
        notes: null,
        digital: null,
        depot: null
      })) as unknown as OwnedRollingStockView[];

      const { container } = render(RollingStockList, {
        props: {
          railwayModelId: 'trn:railway-model:acme:test-001',
          rollingStocks: manyStocks
        }
      });

      // Verify all cards are rendered
      const cardContainer = container.querySelector('.space-y-4');
      expect(cardContainer?.children.length).toBe(50);
    });
  });
});
