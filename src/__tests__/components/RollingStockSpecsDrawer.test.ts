import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import RollingStockSpecsDrawer from '#lib/features/catalog/components/RollingStockSpecsDrawer.svelte';
import type { RailwayModelId, RollingStockId } from '#lib/bindings.ts';

// ── Mock #lib/bindings ───────────────────────────────────────────────────────
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getRailwayModelById: vi.fn(),
    getRailwayCompanies: vi.fn().mockResolvedValue([]),
    getLiveries: vi.fn(),
    getCouplerTypes: vi.fn().mockResolvedValue([]),
    getPrototypes: vi.fn(),
    updateRollingStock: vi.fn()
  }
}));

// ── Mock Paraglide messages ──────────────────────────────────────────────────
// NOTE: vi.mock is hoisted so factories must be fully self-contained.
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  specs_drawer_field_headlights: () => 'Headlights',
  specs_drawer_field_coupler_type: () => 'Coupler type',
  specs_drawer_select_socket_first: () => 'Select a socket first…',
  vehicle_interior_lights: () => 'Interior lights',
  vehicle_minimum_radius: () => 'Minimum radius',
  boolean_not_applicable: () => 'Not Applicable',
  boolean_not_applicable_short: () => 'N/A',
  model_detail_chassis_plastic: () => 'Plastic',
  model_detail_chassis_metal_die_cast: () => 'Metal die-cast',
  model_detail_control_dcc_ready: () => 'DCC Ready',
  model_detail_control_dcc_fitted: () => 'DCC Fitted',
  model_detail_control_dcc_sound: () => 'DCC Sound',
  model_detail_control_analogue: () => 'Analogue (No DCC)',
  model_detail_coupler_wires: () => 'Wires',
  model_detail_coupler_none: () => 'None',
  specs_drawer_title: () => 'Edit Specifications',
  specs_drawer_subtitle: () => 'Manage the rolling stock specifications',
  specs_drawer_cancel: () => 'Cancel',
  specs_drawer_save: () => 'Save',
  specs_drawer_save_error: () => 'Failed to save. Please try again.',
  specs_drawer_save_success: () => 'Saved successfully.',
  drawer_discard_title: () => 'Unsaved Changes',
  drawer_discard_description: () => 'You have unsaved changes. Discard them?',
  drawer_discard_confirm: () => 'Discard',
  drawer_discard_cancel: () => 'Cancel',
  specs_drawer_section_identification: () => 'Identification',
  specs_drawer_section_technical: () => 'Technical',
  specs_drawer_section_control: () => 'Control',
  specs_drawer_section_coupling: () => 'Coupling',
  rolling_stock_create_section_prototype: () => 'Prototype',
  rolling_stock_field_railway_company: () => 'Railway Company',
  rolling_stock_field_series_code: () => 'Series Code',
  rolling_stock_field_road_number: () => 'Road Number',
  rolling_stock_field_friendly_name: () => 'Friendly Name',
  rolling_stock_field_livery: () => 'Livery',
  rolling_stock_field_depot: () => 'Depot',
  rolling_stock_field_length: () => 'Length',
  rolling_stock_placeholder_series_code: () => 'e.g. Re 4/4',
  rolling_stock_placeholder_series: () => 'e.g. Re 4/4 II, Class 37',
  rolling_stock_placeholder_road_number: () => 'e.g. 218 101-3',
  rolling_stock_placeholder_friendly_name: () => 'e.g. Highland Chief',
  rolling_stock_placeholder_livery: () => 'e.g. Swiss Federal',
  rolling_stock_placeholder_depot: () => 'e.g. Basel',
  model_rolling_stock_field_company: () => 'Company',
  rolling_stock_select_company: () => '— Select company —',
  rolling_stock_prototype_search_placeholder: () => 'Search prototype library…',
  rolling_stock_prototype_no_results: () => 'No prototypes found',
  rolling_stock_prototype_clear: () => 'Clear prototype',
  specs_drawer_field_flywheel: () => 'Flywheel Fitted',
  specs_drawer_field_body_material: () => 'Body Material',
  specs_drawer_field_chassis_material: () => 'Chassis Material',
  specs_drawer_field_lighting: () => 'Lighting',
  specs_drawer_field_control_type: () => 'Control Type',
  specs_drawer_field_dcc_interface: () => 'DCC Interface',
  specs_drawer_field_coupling_socket: () => 'Coupling Socket',
  specs_drawer_field_sprung_buffers: () => 'Sprung Buffers',
  specs_drawer_field_close_coupling: () => 'Close Couplers',
  specs_drawer_field_digital_shunting: () => 'Digital Shunting',
  boolean_yes: () => 'Yes',
  boolean_no: () => 'No',
  action_close: () => 'close'
}));
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  specs_drawer_field_headlights: () => 'Headlights',
  specs_drawer_field_coupler_type: () => 'Coupler type',
  specs_drawer_select_socket_first: () => 'Select a socket first…',
  vehicle_interior_lights: () => 'Interior lights',
  vehicle_minimum_radius: () => 'Minimum radius',
  boolean_not_applicable: () => 'Not Applicable',
  boolean_not_applicable_short: () => 'N/A',
  model_detail_chassis_plastic: () => 'Plastic',
  model_detail_chassis_metal_die_cast: () => 'Metal die-cast',
  model_detail_control_dcc_ready: () => 'DCC Ready',
  model_detail_control_dcc_fitted: () => 'DCC Fitted',
  model_detail_control_dcc_sound: () => 'DCC Sound',
  model_detail_control_analogue: () => 'Analogue (No DCC)',
  model_detail_coupler_wires: () => 'Wires',
  model_detail_coupler_none: () => 'None',
  specs_drawer_title: () => 'Edit Specifications',
  specs_drawer_subtitle: () => 'Manage the rolling stock specifications',
  specs_drawer_cancel: () => 'Cancel',
  specs_drawer_save: () => 'Save',
  specs_drawer_save_error: () => 'Failed to save. Please try again.',
  specs_drawer_save_success: () => 'Saved successfully.',
  drawer_discard_title: () => 'Unsaved Changes',
  drawer_discard_description: () => 'You have unsaved changes. Discard them?',
  drawer_discard_confirm: () => 'Discard',
  drawer_discard_cancel: () => 'Cancel',
  specs_drawer_section_identification: () => 'Identification',
  specs_drawer_section_technical: () => 'Technical',
  specs_drawer_section_control: () => 'Control',
  specs_drawer_section_coupling: () => 'Coupling',
  rolling_stock_create_section_prototype: () => 'Prototype',
  rolling_stock_field_railway_company: () => 'Railway Company',
  rolling_stock_field_series_code: () => 'Series Code',
  rolling_stock_field_road_number: () => 'Road Number',
  rolling_stock_field_friendly_name: () => 'Friendly Name',
  rolling_stock_field_livery: () => 'Livery',
  rolling_stock_field_depot: () => 'Depot',
  rolling_stock_field_length: () => 'Length',
  rolling_stock_placeholder_series_code: () => 'e.g. Re 4/4',
  rolling_stock_placeholder_series: () => 'e.g. Re 4/4 II, Class 37',
  rolling_stock_placeholder_road_number: () => 'e.g. 218 101-3',
  rolling_stock_placeholder_friendly_name: () => 'e.g. Highland Chief',
  rolling_stock_placeholder_livery: () => 'e.g. Swiss Federal',
  rolling_stock_placeholder_depot: () => 'e.g. Basel',
  model_rolling_stock_field_company: () => 'Company',
  rolling_stock_select_company: () => '— Select company —',
  rolling_stock_prototype_search_placeholder: () => 'Search prototype library…',
  rolling_stock_prototype_no_results: () => 'No prototypes found',
  rolling_stock_prototype_clear: () => 'Clear prototype',
  specs_drawer_field_flywheel: () => 'Flywheel Fitted',
  specs_drawer_field_body_material: () => 'Body Material',
  specs_drawer_field_chassis_material: () => 'Chassis Material',
  specs_drawer_field_lighting: () => 'Lighting',
  specs_drawer_field_control_type: () => 'Control Type',
  specs_drawer_field_dcc_interface: () => 'DCC Interface',
  specs_drawer_field_coupling_socket: () => 'Coupling Socket',
  specs_drawer_field_sprung_buffers: () => 'Sprung Buffers',
  specs_drawer_field_close_coupling: () => 'Close Couplers',
  specs_drawer_field_digital_shunting: () => 'Digital Shunting',
  boolean_yes: () => 'Yes',
  boolean_no: () => 'No',
  action_close: () => 'close'
}));

vi.mock('#lib/toaster.ts', () => ({
  toaster: { error: vi.fn(), success: vi.fn() }
}));

// ── Import mocked commands AFTER vi.mock declarations ────────────────────────
import { commands } from '#lib/bindings.ts';
import { e646, e656, makeLivery } from '../lib/features/prototypes/fixtures';

// ── Test fixtures ─────────────────────────────────────────────────────────────
const RAILWAY_MODEL_ID = 'trn:railway-model:rivarossi:hr2906' as RailwayModelId;
const ROLLING_STOCK_ID = 'trn:rolling-stock:rs-001' as RollingStockId;

const livery = makeLivery();

/** A fully-populated locomotive fixture for the drawer */
const mockLocomotive = {
  id: ROLLING_STOCK_ID,
  category: 'LOCOMOTIVE',
  railway: { railwayCompanyId: 'trn:railway-company:fs', display: 'FS', countryCode: 'IT' },
  prototypeId: e656.id,
  seriesCode: 'E.656',
  series: null,
  liveryId: livery.id,
  livery: livery.name,
  rollingStockType: 'ELECTRIC_LOCOMOTIVE',
  serviceLevel: null,
  friendlyName: 'Caimano',
  ownValues: { rollingStockType: null, serviceLevel: null, friendlyName: null },
  lengthOverBuffer: null,
  technicalSpecifications: {
    minimum_radius: null,
    flywheel_fitted: 'YES',
    body_shell: 'METAL_DIE_CAST',
    chassis: 'PLASTIC',
    interior_lights: 'NO',
    lights: 'YES',
    sprung_buffers: null,
    coupling: {
      socket: 'NEM_362',
      close_couplers: null,
      digital_shunting: null
    }
  },
  roadNumber: '656 001',
  depot: 'Milano Centrale',
  dccInterface: 'NEXT_18',
  control: 'DCC_FITTED',
  isDummy: false
};

const mockRailwayModelView = {
  id: RAILWAY_MODEL_ID,
  manufacturer: { id: 'rivarossi', name: 'Rivarossi' },
  productCode: 'HR2906',
  description: 'Test model',
  details: null,
  powerMethod: 'DC',
  scale: 'H0',
  epoch: 'IV',
  category: 'Electric Locomotive',
  deliveryDate: null,
  availabilityStatus: null,
  metadata: { version: 1, created_at: '2024-01-01', updated_at: '2024-01-01' },
  rollingStock: [mockLocomotive]
};

// ── Setup ─────────────────────────────────────────────────────────────────────
beforeEach(() => {
  vi.mocked(commands.getRailwayModelById).mockResolvedValue(mockRailwayModelView as never);
  vi.mocked(commands.updateRollingStock).mockReset().mockResolvedValue(null);
  vi.mocked(commands.getPrototypes).mockResolvedValue([e646, e656] as never);
  vi.mocked(commands.getLiveries).mockResolvedValue([livery] as never);
});

// ── Tests ─────────────────────────────────────────────────────────────────────
describe('RollingStockSpecsDrawer', () => {
  it.each([
    ['Minimum radius (mm)', '-3'],
    ['Length (mm)', '0']
  ])('says at the field that %s must be greater than zero', async (label, value) => {
    render(RollingStockSpecsDrawer, {
      props: {
        open: true,
        railwayModelId: RAILWAY_MODEL_ID,
        rollingStockId: ROLLING_STOCK_ID,
        ownedRollingStockId: 'owned-rs-1',
        section: 'technical',
        onClose: vi.fn()
      }
    });
    await fireEvent.input(await screen.findByLabelText(label), { target: { value } });
    // The message must be seen even when the section is folded
    await fireEvent.click(screen.getByText('Technical'));
    await waitFor(() => expect(screen.queryByLabelText(label)).toBeNull());

    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));

    const field = await screen.findByLabelText(label);
    expect(field).toHaveAccessibleDescription('Enter a number greater than zero.');
    await waitFor(() => expect(field).toHaveFocus());
    expect(screen.queryByText('Failed to save. Please try again.')).not.toBeInTheDocument();
    expect(commands.updateRollingStock).not.toHaveBeenCalled();
  });

  describe('Field population (FR-022–FR-026)', () => {
    it('populates all identification fields and all four sections from getRailwayModelById response', async () => {
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose: vi.fn()
        }
      });

      // Wait for loadData to complete
      await screen.findByDisplayValue('656 001');

      // Road number, livery, depot
      expect((container.querySelector('#proto-road-number') as HTMLInputElement)?.value).toBe(
        '656 001'
      );
      expect(container.querySelector('#proto-prototype')).toHaveTextContent('FS · E.656 · Caimano');
      expect(container.querySelector('#proto-livery')).toHaveTextContent('Brown / isabella');
      expect((container.querySelector('#proto-depot') as HTMLInputElement)?.value).toBe(
        'Milano Centrale'
      );

      // All four section headers are always visible (even when collapsed)
      expect(container.textContent).toContain('Prototype');
      expect(container.textContent).toContain('Technical');
      expect(container.textContent).toContain('Control');
      expect(container.textContent).toContain('Coupling');

      // Expand Technical and Coupling sections to access their fields
      fireEvent.click(screen.getByText('Technical'));
      fireEvent.click(screen.getByText('Coupling'));

      await waitFor(() => {
        expect(container.querySelector('#drawer-flywheel')).not.toBeNull();
      });

      // Technical spec selects
      const flywheel = container.querySelector('#drawer-flywheel') as HTMLButtonElement;
      const bodyShell = container.querySelector('#drawer-body-shell') as HTMLButtonElement;
      const couplingSocket = container.querySelector(
        '#drawer-coupling-socket'
      ) as HTMLButtonElement;
      expect(flywheel?.textContent?.trim()).toBe('Yes');
      expect(bodyShell?.textContent?.trim()).toBe('Metal die-cast');
      expect(couplingSocket?.textContent?.trim()).toBe('NEM 362');
    });
  });

  describe('FR-027: Dirty-check confirmation dialog', () => {
    it('shows a confirmation dialog when closing the drawer with unsaved changes', async () => {
      const onClose = vi.fn();
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose
        }
      });

      // Wait for drawer to load
      await screen.findByDisplayValue('656 001');

      // Modify a field to make the form dirty
      const numberInput = container.querySelector('#proto-road-number') as HTMLInputElement;
      numberInput.value = '656 002';
      await fireEvent.input(numberInput);

      // Click the close (X) button
      const closeBtn = container.querySelector('[aria-label="close"]') as HTMLElement;
      await fireEvent.click(closeBtn);

      // Confirmation dialog should appear
      await screen.findByText('Unsaved Changes');

      // onClose should NOT have been called yet
      expect(onClose).not.toHaveBeenCalled();
    });

    it('calls onClose and discards changes when user confirms discard', async () => {
      const onClose = vi.fn();
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose
        }
      });

      // Wait for drawer to load
      await screen.findByDisplayValue('656 001');

      // Make the form dirty
      const numberInput = container.querySelector('#proto-road-number') as HTMLInputElement;
      numberInput.value = '656 002';
      await fireEvent.input(numberInput);

      // Click close to trigger dirty-check
      const closeBtn = container.querySelector('[aria-label="close"]') as HTMLElement;
      await fireEvent.click(closeBtn);

      // Wait for dialog to appear and click "Discard"
      await screen.findByText('Unsaved Changes');

      const discardBtn = Array.from(container.querySelectorAll('button')).find(
        (b) => b.textContent?.trim() === 'Discard'
      ) as HTMLElement;
      await fireEvent.click(discardBtn);

      expect(onClose).toHaveBeenCalled();
    });

    it('does not close and hides dialog when user cancels the discard', async () => {
      const onClose = vi.fn();
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose
        }
      });

      await screen.findByDisplayValue('656 001');

      // Make dirty and trigger dirty-check dialog
      const numberInput = container.querySelector('#proto-road-number') as HTMLInputElement;
      numberInput.value = '656 002';
      await fireEvent.input(numberInput);

      const closeBtn = container.querySelector('[aria-label="close"]') as HTMLElement;
      await fireEvent.click(closeBtn);

      await screen.findByText('Unsaved Changes');

      // Click the "Cancel" button in the dialog (not the drawer's Cancel)
      const dialogCancelBtns = Array.from(container.querySelectorAll('button')).filter(
        (b) => b.textContent?.trim() === 'Cancel'
      );
      // The last Cancel button belongs to the confirmation dialog
      const dialogCancelBtn = dialogCancelBtns[dialogCancelBtns.length - 1] as HTMLElement;
      await fireEvent.click(dialogCancelBtn);

      // Dialog should be dismissed
      await waitFor(() => {
        expect(container.textContent).not.toContain('Unsaved Changes');
      });

      // Drawer should still be open (onClose not called)
      expect(onClose).not.toHaveBeenCalled();
    });
  });

  describe('Lengths with decimals', () => {
    it('shows them and saves them unrounded', async () => {
      vi.mocked(commands.getRailwayModelById).mockResolvedValue({
        ...mockRailwayModelView,
        rollingStock: [
          {
            ...mockLocomotive,
            lengthOverBuffer: { millimeters: '172.5', inches: null },
            technicalSpecifications: {
              ...mockLocomotive.technicalSpecifications,
              minimum_radius: '357.5'
            }
          }
        ]
      } as never);
      render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          section: 'technical',
          onClose: vi.fn()
        }
      });
      const length = await screen.findByLabelText<HTMLInputElement>('Length (mm)');
      const radius = screen.getByLabelText<HTMLInputElement>('Minimum radius (mm)');
      expect(length).toHaveValue(172.5);
      expect(radius).toHaveValue(357.5);
      expect(length).toBeValid();
      expect(radius).toBeValid();

      await fireEvent.input(length, { target: { value: '172.25' } });
      await fireEvent.input(radius, { target: { value: '360.75' } });
      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));

      await waitFor(() =>
        expect(commands.updateRollingStock).toHaveBeenCalledExactlyOnceWith(
          expect.objectContaining({
            length: { millimeters: 172.25 },
            specifications: expect.objectContaining({ minimumRadius: 360.75 })
          })
        )
      );
    });
  });

  describe('FR-028: Save failure keeps drawer open with values preserved', () => {
    it('shows inline error, keeps drawer open, and preserves values when updateRollingStock rejects', async () => {
      vi.mocked(commands.updateRollingStock).mockRejectedValue(new Error('database is locked'));

      const onClose = vi.fn();
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose
        }
      });

      // Wait for drawer to load
      await screen.findByDisplayValue('656 001');

      // Change a value so we have something to save
      const numberInput = container.querySelector('#proto-road-number') as HTMLInputElement;
      await fireEvent.input(numberInput, { target: { value: '656 002' } });

      // Click the Save button
      const saveBtn = Array.from(container.querySelectorAll('button')).find(
        (b) => b.textContent?.includes('Save') && !b.disabled
      ) as HTMLElement;
      await fireEvent.click(saveBtn);

      // Wait for save to complete (error case)
      await waitFor(() => {
        expect(commands.updateRollingStock).toHaveBeenCalled();
      });

      // Inline error should be shown
      await screen.findByText('Failed to save. Please try again.');

      // Drawer should still be open (onClose not called)
      expect(onClose).not.toHaveBeenCalled();

      // Entered values should be preserved in the form
      const stillVisible = container.querySelector('#proto-road-number') as HTMLInputElement;
      expect(stillVisible?.value).toBe('656 002');
    });
  });

  describe('Prototype', () => {
    function open(onClose = vi.fn()) {
      render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose
        }
      });
      return screen.findByLabelText(/^Prototype/);
    }

    it('saves another prototype, keeping the livery of the same company', async () => {
      await fireEvent.click(await open());
      await fireEvent.click(await screen.findByRole('button', { name: /E\.646 · First series/ }));
      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));

      await waitFor(() =>
        expect(commands.updateRollingStock).toHaveBeenCalledExactlyOnceWith(
          expect.objectContaining({
            railwayModelId: RAILWAY_MODEL_ID,
            rollingStockId: ROLLING_STOCK_ID,
            prototype: {
              prototypeId: e646.id,
              liveryId: livery.id,
              rollingStockType: null,
              serviceLevel: null,
              friendlyName: null
            }
          })
        )
      );
    });

    it('saves a nickname of the single vehicle', async () => {
      await open();
      const nickname = await screen.findByLabelText('Nickname of this vehicle');
      expect(nickname).toHaveAttribute('placeholder', 'Caimano');
      await fireEvent.input(nickname, { target: { value: 'Pirata' } });
      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));

      await waitFor(() =>
        expect(commands.updateRollingStock).toHaveBeenCalledWith(
          expect.objectContaining({
            prototype: expect.objectContaining({ prototypeId: e656.id, friendlyName: 'Pirata' })
          })
        )
      );
    });

    it('leaves the prototype alone when something else changes', async () => {
      const onClose = vi.fn();
      await open(onClose);
      await fireEvent.input(await screen.findByDisplayValue('656 001'), {
        target: { value: '656 002' }
      });
      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));

      await waitFor(() => expect(onClose).toHaveBeenCalled());
      expect(commands.updateRollingStock).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({ prototype: undefined, length: undefined, coupler: undefined })
      );
    });
  });

  describe('Minimum radius', () => {
    async function openAndSave(stored: string | null, typed: string | null) {
      vi.mocked(commands.updateRollingStock).mockClear();
      vi.mocked(commands.getRailwayModelById).mockResolvedValue({
        ...mockRailwayModelView,
        rollingStock: [
          {
            ...mockLocomotive,
            technicalSpecifications: {
              ...mockLocomotive.technicalSpecifications,
              minimum_radius: stored
            }
          }
        ]
      } as never);
      render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose: vi.fn()
        }
      });
      const roadNumber = await screen.findByDisplayValue('656 001');

      if (typed === null) {
        await fireEvent.input(roadNumber, { target: { value: '656 002' } });
      } else {
        await fireEvent.click(screen.getByRole('button', { name: 'Technical' }));
        await fireEvent.input(await screen.findByLabelText('Minimum radius (mm)'), {
          target: { value: typed }
        });
      }
      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
      await waitFor(() => {
        expect(commands.updateRollingStock).toHaveBeenCalledTimes(1);
      });
      return vi.mocked(commands.updateRollingStock).mock.calls[0][0].specifications.minimumRadius;
    }

    it('saves the value typed in', async () => {
      expect(await openAndSave(null, '360')).toBe(360);
    });

    it('keeps the stored value when another field changes', async () => {
      expect(await openAndSave('420.5', null)).toBe(420.5);
    });

    it('clears the stored value when the field is emptied', async () => {
      expect(await openAndSave('420.5', '')).toBeNull();
    });
  });

  describe('Fitted coupler', () => {
    const coupler = {
      id: 'coupler-1',
      manufacturer: 'Roco',
      name: 'Universal',
      compatible_socket: 'NEM_362'
    };

    async function openWith(socket: string | null, props: Record<string, unknown> = {}) {
      vi.mocked(commands.updateRollingStock).mockClear();
      vi.mocked(commands.getCouplerTypes).mockResolvedValue([coupler] as never);
      vi.mocked(commands.getRailwayModelById).mockResolvedValue({
        ...mockRailwayModelView,
        rollingStock: [
          {
            ...mockLocomotive,
            technicalSpecifications: {
              ...mockLocomotive.technicalSpecifications,
              coupling: { socket, close_couplers: null, digital_shunting: null }
            }
          }
        ]
      } as never);
      render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          currentCouplerId: 'coupler-1',
          section: 'coupling' as const,
          onClose: vi.fn(),
          ...props
        }
      });
      await screen.findByDisplayValue('656 001');
    }

    it.each(['NEM_362', null])('is shown and kept with the socket %s', async (socket) => {
      await openWith(socket);
      expect(await screen.findByText('Roco Universal')).toBeInTheDocument();

      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(commands.updateRollingStock).toHaveBeenCalledOnce());
      expect(commands.updateRollingStock).toHaveBeenCalledWith(
        expect.objectContaining({ coupler: undefined })
      );
    });

    it('is left out of a wishlist', async () => {
      await openWith('NEM_362', { showCouplerType: false });
      expect(screen.getByRole('button', { name: 'Coupling' })).toHaveAttribute(
        'aria-expanded',
        'true'
      );
      expect(screen.queryByText('Coupler type')).toBeNull();
    });
  });

  describe('Clean close (no dirty state)', () => {
    it('calls onClose immediately when form is clean and close is triggered', async () => {
      const onClose = vi.fn();
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: true,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose
        }
      });

      await screen.findByDisplayValue('656 001');

      // Click the close button without making any changes
      const closeBtn = container.querySelector('[aria-label="close"]') as HTMLElement;
      await fireEvent.click(closeBtn);

      // onClose should be called immediately (no dirty-check dialog)
      expect(onClose).toHaveBeenCalled();
      expect(container.textContent).not.toContain('Unsaved Changes');
    });
  });

  describe('Failed load', () => {
    const OTHER_ID = 'trn:rolling-stock:rs-002' as RollingStockId;
    const other = { ...mockLocomotive, id: OTHER_ID, roadNumber: '656 002', depot: 'Verona' };
    const props = {
      railwayModelId: RAILWAY_MODEL_ID,
      rollingStockId: ROLLING_STOCK_ID,
      ownedRollingStockId: 'owned-rs-1',
      onClose: vi.fn()
    };
    const model = { ...mockRailwayModelView, rollingStock: [mockLocomotive, other] } as never;

    beforeEach(() => {
      vi.mocked(commands.updateRollingStock).mockClear();
      vi.mocked(commands.getRailwayModelById).mockResolvedValue(model);
    });

    it('never offers the values of the vehicle that was open before', async () => {
      const { rerender } = render(RollingStockSpecsDrawer, { props: { ...props, open: true } });
      await screen.findByDisplayValue('656 001');
      await rerender({ open: false });

      vi.mocked(commands.getRailwayModelById).mockRejectedValueOnce(new Error('locked'));
      await rerender({ open: true, rollingStockId: OTHER_ID, ownedRollingStockId: 'owned-rs-2' });
      expect(await screen.findByRole('alert')).toHaveTextContent(
        'Could not load the specifications'
      );
      expect(screen.queryByDisplayValue('656 001')).toBeNull();
      const save = screen.getByRole('button', { name: 'Save' });
      expect(save).toBeDisabled();
      await fireEvent.click(save);
      expect(commands.updateRollingStock).not.toHaveBeenCalled();

      await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
      await screen.findByDisplayValue('656 002');
      await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
      await waitFor(() =>
        expect(commands.updateRollingStock).toHaveBeenCalledWith(
          expect.objectContaining({
            rollingStockId: OTHER_ID,
            specifications: expect.objectContaining({ roadNumber: '656 002' })
          })
        )
      );
    });

    it('ignores the late answer for the vehicle that was open before', async () => {
      let answerFirst: (value: never) => void = () => {};
      vi.mocked(commands.getRailwayModelById).mockReturnValueOnce(
        new Promise((resolve) => (answerFirst = resolve))
      );
      const { rerender } = render(RollingStockSpecsDrawer, { props: { ...props, open: true } });
      await rerender({ open: false });
      await rerender({ open: true, rollingStockId: OTHER_ID, ownedRollingStockId: 'owned-rs-2' });
      await screen.findByDisplayValue('656 002');

      answerFirst(model);
      await new Promise((resolve) => setTimeout(resolve));
      expect(screen.getByDisplayValue('656 002')).toBeInTheDocument();
      expect(screen.queryByDisplayValue('656 001')).toBeNull();
    });
  });

  describe('Closed state', () => {
    it('renders nothing when open=false', () => {
      const { container } = render(RollingStockSpecsDrawer, {
        props: {
          open: false,
          railwayModelId: RAILWAY_MODEL_ID,
          rollingStockId: ROLLING_STOCK_ID,
          ownedRollingStockId: 'owned-rs-1',
          onClose: vi.fn()
        }
      });

      expect(container.querySelector('[role="dialog"]')).toBeNull();
      expect(commands.getRailwayModelById).not.toHaveBeenCalled();
    });
  });
});
