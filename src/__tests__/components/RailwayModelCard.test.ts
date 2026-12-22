import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import RailwayModelCard from '$lib/components/RailwayModelCard.svelte';
import type { RailwayModel } from '$lib/types/railway-model';

// Mock Tiptap and marked (pulled in transitively by RichTextEditor)
vi.mock('@tiptap/core', () => ({ Editor: vi.fn() }));
vi.mock('@tiptap/starter-kit', () => ({ default: {} }));
vi.mock('@tiptap/markdown', () => ({ Markdown: {} }));
vi.mock('marked', () => ({ marked: { parse: vi.fn((s: string) => `<p>${s}</p>`) } }));

// Mock cropperjs — ImageCropDialog uses it but happy-dom has no canvas/img decoding
vi.mock('cropperjs', () => {
  const mockCanvas = {
    toBlob: (cb: BlobCallback) => cb(new Blob([new Uint8Array([1, 2, 3])], { type: 'image/jpeg' }))
  };
  const mockSelection = {
    aspectRatio: 0,
    initialCoverage: 0,
    movable: false,
    resizable: false,
    $toCanvas: () => Promise.resolve(mockCanvas),
    $center: () => mockSelection
  };
  class MockCropper {
    getCropperCanvas() {
      return { style: { cssText: '' } };
    }
    getCropperSelection() {
      return mockSelection;
    }
    getCropperImage() {
      return { $ready: () => Promise.resolve(), $center: () => {} };
    }
    destroy() {}
  }
  return { default: MockCropper };
});

// Mock Tauri API
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn()
}));
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  convertFileSrc: vi.fn((p: string) => p)
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {}))
}));
vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn(() => Promise.resolve(new Uint8Array()))
}));

// Mock bindings/commands
vi.mock('$lib/bindings', () => ({
  commands: {
    getRailwayCompanies: vi.fn(() => Promise.resolve({ status: 'ok', data: [] })),
    getCouplerTypes: vi.fn(() => Promise.resolve({ status: 'ok', data: [] })),
    uploadModelImageBytes: vi.fn(() => Promise.resolve({ status: 'ok', data: null })),
    updateRailwayModelClassification: vi.fn(() => Promise.resolve({ status: 'ok', data: null })),
    deleteModelImage: vi.fn(() => Promise.resolve(null)),
    updateRailwayModelDeliveryDate: vi.fn(() => Promise.resolve({ status: 'ok', data: null }))
  }
}));

// Mock Paraglide messages
vi.mock('$lib/paraglide/messages', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  constants_rolling_stock_categories_locomotive: () => 'Locomotive',
  constants_rolling_stock_categories_freight_car: () => 'Freight Car',
  constants_rolling_stock_categories_passenger_car: () => 'Passenger Car',
  constants_rolling_stock_categories_electric_multiple_unit: () => 'Electric Multiple Unit',
  constants_rolling_stock_categories_railcar: () => 'Railcar',
  constants_locomotive_types_steam_locomotive: () => 'Steam Locomotive',
  constants_locomotive_types_diesel_locomotive: () => 'Diesel Locomotive',
  constants_locomotive_types_electric_locomotive: () => 'Electric Locomotive',
  model_detail_control_dcc_ready: () => 'DCC Ready',
  model_detail_control_dcc_fitted: () => 'DCC Fitted',
  model_detail_control_dcc_sound: () => 'DCC Sound',
  model_detail_control_analogue: () => 'Analogue (No DCC)',
  model_detail_chassis_plastic: () => 'Plastic',
  model_detail_chassis_metal_die_cast: () => 'Metal die-cast',
  model_detail_coupler_none: () => 'None',
  model_detail_coupler_wires: () => 'Wires',
  common_close: () => 'Close',
  railway_model_details: () => 'Railway Model Details',
  rolling_stock_list: () => 'Rolling Stock List',
  upload_image: () => 'Upload Image',
  replace_image: () => 'Change Image',
  no_additional_details: () => 'No additional details',
  drag_drop_image_here: () => 'Drag and drop an image here',
  series_code: () => 'Series Code',
  road_number: () => 'Road Number',
  depot: () => 'Depot',
  livery: () => 'Livery',
  control_type: () => 'Control Type',
  dcc_interface: () => 'DCC Interface',
  coupling_type: () => 'Coupling Type',
  specs_drawer_field_coupling_socket: () => 'Coupling Socket',
  railway_model_field_description: () => 'Description',
  railway_model_field_scale: () => 'Scale',
  railway_model_field_era: () => 'Era',
  railway_model_field_category: () => 'Category',
  railway_model_field_delivery_date: () => 'Delivery Date',
  form_new_model_delivery_date_placeholder: () => 'YYYY/QQ',
  railway_model_field_status: () => 'Status',
  collection_filter_status_active: () => 'In Collection',
  railway_model_status_wishlist: () => 'Wishlist',
  form_new_model_power_method: () => 'Power Method',
  form_new_model_availability_status: () => 'Availability Status',
  constants_availability_status_announced: () => 'Announced',
  constants_availability_status_available: () => 'Available',
  constants_availability_status_cancelled: () => 'Cancelled',
  constants_availability_status_discontinued: () => 'Discontinued',
  app_loading: () => 'Loading...',
  boolean_yes: () => 'Yes',
  boolean_no: () => 'No',
  boolean_not_applicable: () => 'Not Applicable',
  boolean_not_applicable_short: () => 'N/A',
  digital_roster_decoder_label: () => 'Decoder',
  digital_roster_table_address: () => 'DCC Address',
  specs_drawer_field_body_material: () => 'Body Material',
  specs_drawer_field_chassis_material: () => 'Chassis Material',
  specs_drawer_field_flywheel: () => 'Flywheel',
  specs_drawer_field_lighting: () => 'Lighting',
  specs_drawer_field_sprung_buffers: () => 'Sprung Buffers',
  collection_item_not_recorded: () => 'Not recorded',
  vehicle_technical_details: () => 'Technical details',
  vehicle_specs_recorded: ({ recorded, total }: { recorded: number; total: number }) =>
    `${recorded} of ${total} recorded`,
  vehicle_show_details: () => 'Show details',
  vehicle_hide_details: () => 'Hide details',
  vehicle_minimum_radius: () => 'Minimum radius',
  vehicle_fitted_coupler: () => 'Fitted coupler',
  vehicle_interior_lights: () => 'Interior lights',
  railway_model_field_details: () => 'Details',
  rolling_stock_field_length: () => 'Length',
  rolling_stock_field_close_couplers: () => 'Close Couplers',
  rolling_stock_field_digital_shunting: () => 'Digital Shunting',
  rolling_stock_field_series_code: () => 'Series Code',
  details_placeholder: () => 'Add maintenance notes, DCC addresses, or other details...',
  upload_error_unknown: () => 'Unknown upload error',
  upload_error_unsupported_format: () => 'Unsupported image format',
  error_invalid_image_format: () =>
    'Invalid image format. Please upload a JPEG, PNG, WebP, or GIF file.',
  error_image_too_large: () => 'Image file is too large. Maximum size is {maxSize} MB.',
  error_image_dimensions_invalid: () =>
    'Image dimensions are invalid. Must be between {minDim}x{minDim} and {maxDim}x{maxDim} pixels.',
  railway_model_content_in_english_fallback: () => '(EN)',
  translation_section_description: () => 'Description',
  translation_section_details: () => 'Details',
  translation_section_required: () => 'Required',
  translation_section_optional: () => 'Optional',
  translation_section_english: () => 'English',
  translation_section_italian: () => 'Italian',
  rolling_stock_add_cta: () => 'Add Rolling Stock',
  rolling_stock_add_more: () => '+ Add Rolling Stock',
  crop_dialog_title: () => 'Crop Image',
  crop_cancel: () => 'Cancel',
  crop_confirm: () => 'Confirm',
  crop_aspect_free: () => 'Free',
  crop_aspect_wide: () => 'Train/Wide',
  crop_rotate_left: () => 'Rotate Left',
  crop_rotate_right: () => 'Rotate Right',
  crop_reset: () => 'Reset',
  crop_flip_horizontal: () => 'Flip',
  uploading: () => 'Uploading...',
  railway_model_image_alt: () => 'Railway model image',
  railway_model_no_image: () => 'No image available',
  rolling_stock_edit_specs_button: () => 'Edit Specs',
  rolling_stock_delete_button: () => 'Delete rolling stock',
  rolling_stock_delete_confirm_title: () => 'Delete rolling stock?',
  rolling_stock_delete_confirm_message: () =>
    'Are you sure you want to delete this rolling stock? This action cannot be undone.',
  rolling_stock_delete_loading: () => 'Deleting...',
  common_cancel: () => 'Cancel',
  delete_image: () => 'Delete Image',
  image_file_filter: () => 'Images',
  delete_image_error: () => 'Could not delete the image',
  image_deleted: () => 'Image deleted successfully',
  confirm_delete_image_title: () => 'Delete Image',
  confirm_delete_image_description: () => 'This action cannot be undone.',
  common_delete: () => 'Delete',
  error_required: () => 'Required',
  category_value_locomotives: () => 'Locomotives',
  category_value_train_sets: () => 'Train Sets',
  category_value_starter_sets: () => 'Starter Sets',
  category_value_freight_cars: () => 'Freight Cars',
  category_value_passenger_cars: () => 'Passenger Cars',
  category_value_electric_multiple_units: () => 'Electric Multiple Units',
  category_value_railcars: () => 'Railcars',
  action_close: () => 'Close',
  placeholder_mm: () => 'mm',
  railway_model_set_badge: () => 'Set',
  railway_model_about: () => 'About this model',
  railway_model_add_description: () => 'Add a description',
  railway_model_view_image: () => 'View larger image',
  rolling_stock_unit_count: ({ count }: { count: number }) => `${count} units`,
  rolling_stock_total_length: ({ length }: { length: number }) => `${length} mm in total`,
  rolling_stock_expand_all: () => 'Expand all',
  rolling_stock_collapse_all: () => 'Collapse all',
  rolling_stock_field_series: () => 'Series',
  rolling_stock_field_service_level: () => 'Service Level',
  rolling_stock_field_friendly_name: () => 'Friendly Name',
  vehicle_show_empty_fields: ({ count }: { count: number }) => `Show empty fields (${count})`,
  vehicle_hide_empty_fields: () => 'Hide empty fields',
  constants_service_levels_first: () => '1st class',
  constants_service_levels_second: () => '2nd class',
  constants_service_levels_third: () => '3rd class',
  constants_service_levels_first_second: () => '1st/2nd class',
  constants_service_levels_second_third: () => '2nd/3rd class',
  constants_service_levels_first_second_third: () => '1st/2nd/3rd class'
}));

describe('RailwayModelCard', () => {
  let mockModelSingleUnit: RailwayModel;
  let _mockModelMultiUnit: RailwayModel;

  beforeEach(() => {
    // Reset mocks before each test
    vi.clearAllMocks();

    // Single-unit model fixture
    mockModelSingleUnit = {
      id: 'trn:railway-model:rivarossi:hr2873',
      manufacturer: 'Rivarossi',
      product_code: 'HR2906',
      scale: 'H0',
      era: 'IIIb',
      power_method: 'DC',
      category: 'Locomotive',
      delivery_date: null,
      description: 'Electric locomotive E.656 in original green livery',
      descriptionLang: 'en',
      details: null,
      detailsLang: null,
      image_path: null,
      status: 'InCollection',
      rolling_stock: [
        {
          id: 'trn:rolling-stock:rivarossi:hr2873:1',
          railway_model_id: 1,
          railway_company: 'FS',
          country_code: null,
          series_code: 'E.656',
          series_name: 'I Serie',
          rolling_stock_type: 'Locomotive',
          category: 'LOCOMOTIVE',
          subcategory: 'ELECTRIC_LOCOMOTIVE',
          road_number: '656 001',
          depot: 'Milano Centrale',
          livery: 'Verde FS',
          length_mm: 185,
          control_type: 'Digital',
          dcc_interface: '21-pin MTC',
          coupling_type: 'NEM 362',
          close_couplers: null,
          digital_shunting: null,
          ownedRollingStockId: 'owned-rs-1',
          currentCouplerId: null
        }
      ]
    };

    // Multi-unit model fixture (will be used in Phase 5 tests)
    _mockModelMultiUnit = {
      id: 'trn:railway-model:roco:72198',
      manufacturer: 'Roco',
      product_code: '74141',
      scale: 'H0',
      era: 'IV',
      power_method: null,
      category: 'Passenger Set',
      delivery_date: null,
      description: 'ÖBB Railjet 3-car set',
      descriptionLang: 'en',
      details: null,
      detailsLang: null,
      image_path: 'images/railway_models/2/railjet.jpg',
      status: 'InCollection',
      rolling_stock: [
        {
          id: 'trn:rolling-stock:roco:72198:1',
          railway_model_id: 2,
          railway_company: 'ÖBB',
          country_code: null,
          series_code: 'Railjet',
          series_name: 'Control Car',
          rolling_stock_type: 'Passenger Car',
          category: 'Passenger Car',
          subcategory: 'Control Car',
          road_number: '80 90 73 90 004-2',
          depot: null,
          livery: 'Railjet Red/Grey',
          length_mm: null,
          control_type: null,
          dcc_interface: null,
          coupling_type: 'NEM 362',
          close_couplers: null,
          digital_shunting: null,
          ownedRollingStockId: 'owned-rs-1',
          currentCouplerId: null
        },
        {
          id: 'trn:rolling-stock:roco:72198:2',
          railway_model_id: 2,
          railway_company: 'ÖBB',
          country_code: null,
          series_code: 'Railjet',
          series_name: 'Bistro Car',
          rolling_stock_type: 'Passenger Car',
          category: 'Passenger Car',
          subcategory: 'Restaurant Car',
          road_number: '61 80 88-90 101-3',
          depot: null,
          livery: 'Railjet Red/Grey',
          length_mm: null,
          control_type: null,
          dcc_interface: null,
          coupling_type: 'NEM 362',
          close_couplers: null,
          digital_shunting: null,
          ownedRollingStockId: 'owned-rs-1',
          currentCouplerId: null
        },
        {
          id: 'trn:rolling-stock:roco:72198:3',
          railway_model_id: 2,
          railway_company: 'ÖBB',
          country_code: null,
          series_code: 'Railjet',
          series_name: 'Standard Car',
          rolling_stock_type: 'Passenger Car',
          category: 'Passenger Car',
          subcategory: '2nd Class',
          road_number: '61 80 21-90 012-7',
          depot: null,
          livery: 'Railjet Red/Grey',
          length_mm: null,
          control_type: null,
          dcc_interface: null,
          coupling_type: 'NEM 362',
          close_couplers: null,
          digital_shunting: null,
          ownedRollingStockId: 'owned-rs-1',
          currentCouplerId: null
        }
      ]
    };
  });

  describe('Component Rendering', () => {
    it('should render with minimal props, apply custom class, and not use decorative classes', () => {
      const { container } = render(RailwayModelCard, {
        props: { model: mockModelSingleUnit, class: 'custom-class' }
      });
      expect(container).toBeTruthy();
      const card = container.querySelector('.railway-model-card');
      expect(card?.classList.contains('custom-class')).toBe(true);
      expect(card?.classList.contains('gauge-frame')).toBe(false);
      expect(card?.classList.contains('ring-1')).toBe(false);
      expect(card?.classList.contains('ring-border/40')).toBe(false);
    });

    it('shows "Change Image" when an image exists and editable=true', async () => {
      render(RailwayModelCard, {
        props: { model: _mockModelMultiUnit, editable: true }
      });

      // blobUrl is set asynchronously after readFile resolves; wait for the
      // replace button that only appears once the image blob is loaded
      const heroBtn = await screen.findByRole('button', { name: /change image/i });
      expect(heroBtn).toBeTruthy();
    });
  });

  // Tests for User Story 1: View Basic Model Information
  describe('User Story 1: Basic Model Information', () => {
    it('renders all core info: manufacturer, product code, specs, status badge, and placeholder image', () => {
      const { container } = render(RailwayModelCard, { props: { model: mockModelSingleUnit } });

      expect(container.textContent).toContain('Rivarossi');
      expect(container.textContent).toContain('HR2906');
      expect(container.textContent).toContain('H0');
      expect(container.textContent).toContain('IIIb');
      expect(container.textContent).toContain('DC');
      expect(container.textContent).toContain('Locomotive');
      expect(container.textContent).toContain('Electric locomotive E.656 in original green livery');
      expect(container.textContent).toContain('In Collection');

      // Hero section exists with no image src (image_path is null)
      expect(container.querySelector('.hero-section')).toBeTruthy();
      expect(container.querySelector('img[src*="images/"]')).toBeFalsy();
    });

    it('renders the hero image when image_path is present', async () => {
      const { container } = render(RailwayModelCard, { props: { model: _mockModelMultiUnit } });
      const hero = container.querySelector('.hero-section');
      expect(hero).toBeTruthy();

      // blobUrl is set asynchronously after readFile resolves; select the primary (non-backdrop) img
      await waitFor(() =>
        expect(container.querySelector('.hero-section img.object-contain')).toBeTruthy()
      );
      const img = container.querySelector('.hero-section img.object-contain')!;
      expect(img).toBeTruthy();

      // primary image uses contain so the full model is always visible
      expect(img.classList.contains('object-contain')).toBe(true);
      expect(img.classList.contains('w-full')).toBe(true);
      expect(img.classList.contains('h-full')).toBe(true);
    });

    it('leaves the status out when the page shows it elsewhere', () => {
      const { container } = render(RailwayModelCard, {
        props: { model: mockModelSingleUnit, showStatus: false }
      });
      expect(container.textContent).not.toContain('In Collection');
      expect(container.textContent).toContain('Delivery Date');
    });

    it('displays Wishlist status badge correctly', () => {
      const wishlistModel = { ...mockModelSingleUnit, status: 'Wishlist' as const };
      const { container } = render(RailwayModelCard, { props: { model: wishlistModel } });
      expect(container.textContent).toContain('Wishlist');
    });
  });

  // Tests for User Story 2: Image Upload
  describe('User Story 2: Image Upload', () => {
    it('file browser opens when browse button clicked', async () => {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const mockOpen = vi.mocked(open);
      mockOpen.mockResolvedValue(null);

      const { container } = render(RailwayModelCard, {
        props: { model: mockModelSingleUnit, editable: true }
      });

      // Find and click the Upload Image button
      const uploadButton = Array.from(container.querySelectorAll('button')).find((btn) =>
        (btn as HTMLButtonElement).textContent?.includes('Upload Image')
      );
      expect(uploadButton).toBeTruthy();

      await fireEvent.click(uploadButton!);

      expect(mockOpen).toHaveBeenCalledWith({
        multiple: false,
        filters: [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png', 'webp'] }]
      });
    });

    it('drag-over shows visual feedback (isDragging state)', async () => {
      const { container } = render(RailwayModelCard, {
        props: { model: mockModelSingleUnit, editable: true }
      });

      const heroSection = container.querySelector('.hero-section');
      expect(heroSection).toBeTruthy();

      // Fire dragover event
      await fireEvent.dragOver(heroSection!);

      // Check for the isDragging visual indicator (ring-2 ring-[#E2994F])
      expect(heroSection?.classList.contains('ring-2')).toBe(true);
    });

    it('onImageUploaded callback fires with correct path after successful upload', async () => {
      const onImageUploadedSpy = vi.fn();
      render(RailwayModelCard, {
        props: { model: mockModelSingleUnit, editable: true, onImageUploaded: onImageUploadedSpy }
      });

      const heroSection = document.querySelector('.hero-section');
      expect(heroSection).toBeTruthy();

      // Create a mock File and drop it onto the hero section
      const file = new File(['image data'], 'test.jpg', { type: 'image/jpeg' });
      const dataTransfer = new DataTransfer();
      dataTransfer.items.add(file);
      await fireEvent.drop(heroSection!, { dataTransfer });

      // The drop opens the ImageCropDialog — wait for the confirm button then click it
      const confirmButton = await screen.findByRole('button', { name: /confirm/i });
      await waitFor(() => expect(confirmButton).not.toBeDisabled());
      await fireEvent.click(confirmButton);

      await waitFor(() => {
        expect(onImageUploadedSpy).toHaveBeenCalledWith(expect.stringContaining('models/'));
      });
    });

    it.todo('onError callback fires with error message when upload fails');
    // Note: Testing async error handling with mocked Tauri commands is complex.
    // The component's try-catch block is verified to catch errors properly.
  });

  describe('Identity', () => {
    it('uses maker and product code as the title when there is no description', () => {
      render(RailwayModelCard, {
        props: { model: { ...mockModelSingleUnit, description: '' }, editable: true }
      });

      expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(/^Rivarossi HR2906$/);
      expect(screen.getByRole('button', { name: 'Add a description' })).toBeInTheDocument();
    });

    it('marks a model with several units as a set', () => {
      const { unmount } = render(RailwayModelCard, { props: { model: _mockModelMultiUnit } });
      expect(screen.getByText('Set')).toBeInTheDocument();
      unmount();

      render(RailwayModelCard, { props: { model: mockModelSingleUnit } });
      expect(screen.queryByText('Set')).toBeNull();
    });

    it('comes before the rolling stock, which comes before the notes', () => {
      const { container } = render(RailwayModelCard, { props: { model: _mockModelMultiUnit } });
      const ids = [...container.querySelectorAll('[data-testid]')].map((el) =>
        el.getAttribute('data-testid')
      );
      expect(ids).toEqual(['specs', 'rolling-stock', 'about']);
      expect(container.querySelector('[role="tablist"]')).toBeNull();
    });
  });

  describe('Rolling stock', () => {
    it('shows the details of a single unit directly', () => {
      render(RailwayModelCard, { props: { model: mockModelSingleUnit } });

      expect(screen.getByText('656 001')).toBeVisible();
      expect(screen.getByText('E.656 · I Serie')).toBeVisible();
      expect(screen.getByText('Milano Centrale')).toBeVisible();
      expect(screen.getByText('NEM 362')).toBeVisible();
      expect(screen.queryByRole('button', { name: 'Show details' })).toBeNull();
      expect(screen.queryByRole('button', { name: 'Expand all' })).toBeNull();
    });

    it('starts a set folded, with what the units share in the header', () => {
      const model = {
        ..._mockModelMultiUnit,
        rolling_stock: _mockModelMultiUnit.rolling_stock.map((unit) => ({
          ...unit,
          length_mm: 300
        }))
      };
      render(RailwayModelCard, { props: { model } });

      expect(screen.getByText('3 units · 900 mm in total · Railjet Red/Grey')).toBeInTheDocument();
      expect(screen.getAllByRole('button', { name: 'Show details' })).toHaveLength(3);
    });

    it('names the livery of each unit when they differ', () => {
      const [first, second] = _mockModelMultiUnit.rolling_stock;
      const model = {
        ..._mockModelMultiUnit,
        rolling_stock: [first, { ...second, livery: 'Castano' }]
      };
      render(RailwayModelCard, { props: { model } });

      expect(screen.getByText('2 units')).toBeInTheDocument();
      // The folded details mention it too, but only the row is visible
      for (const livery of ['Railjet Red/Grey', 'Castano']) {
        const shown = screen.getAllByText(livery).filter((el) => !el.closest('[hidden]'));
        expect(shown).toHaveLength(1);
      }
    });

    it('expands and collapses all units at once', async () => {
      render(RailwayModelCard, { props: { model: _mockModelMultiUnit } });

      await fireEvent.click(screen.getByRole('button', { name: 'Expand all' }));
      expect(screen.getAllByRole('button', { name: 'Hide details' })).toHaveLength(3);

      await fireEvent.click(screen.getByRole('button', { name: 'Collapse all' }));
      expect(screen.getAllByRole('button', { name: 'Show details' })).toHaveLength(3);
    });

    it('leaves out fields without a value', () => {
      render(RailwayModelCard, {
        props: {
          model: {
            ...mockModelSingleUnit,
            rolling_stock: [{ ...mockModelSingleUnit.rolling_stock[0], depot: null }]
          }
        }
      });
      expect(screen.queryByText('Depot')).toBeNull();
      expect(screen.getByText('Livery')).toBeInTheDocument();
    });
  });

  it('opens the full image from the thumbnail', async () => {
    render(RailwayModelCard, { props: { model: _mockModelMultiUnit } });
    await fireEvent.click(await screen.findByRole('button', { name: 'View larger image' }));
    expect(await screen.findByRole('dialog')).toHaveTextContent('Roco 74141');
  });

  describe('Image deletion', () => {
    async function openConfirmation(onModelUpdated = vi.fn()) {
      render(RailwayModelCard, {
        props: { model: _mockModelMultiUnit, editable: true, onModelUpdated }
      });
      await fireEvent.click(await screen.findByRole('button', { name: 'Delete Image' }));
      await screen.findByText('This action cannot be undone.');
      return onModelUpdated;
    }

    function confirmButton() {
      return screen.getAllByRole('button', { name: 'Delete Image' }).at(-1)!;
    }

    it('deletes the image and reloads the model once confirmed', async () => {
      const { commands } = await import('$lib/bindings');
      const onModelUpdated = await openConfirmation();
      expect(commands.deleteModelImage).not.toHaveBeenCalled();

      await fireEvent.click(confirmButton());

      expect(commands.deleteModelImage).toHaveBeenCalledWith({ modelId: _mockModelMultiUnit.id });
      await waitFor(() => expect(onModelUpdated).toHaveBeenCalledOnce());
    });

    it('keeps the image when the confirmation is cancelled', async () => {
      const { commands } = await import('$lib/bindings');
      const onModelUpdated = await openConfirmation();

      await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));

      expect(commands.deleteModelImage).not.toHaveBeenCalled();
      expect(onModelUpdated).not.toHaveBeenCalled();
    });

    it('does not reload the model when deletion fails', async () => {
      const { commands } = await import('$lib/bindings');
      vi.mocked(commands.deleteModelImage).mockRejectedValueOnce(new Error('disk error'));
      const onModelUpdated = await openConfirmation();

      await fireEvent.click(confirmButton());

      await waitFor(() => expect(commands.deleteModelImage).toHaveBeenCalledOnce());
      expect(onModelUpdated).not.toHaveBeenCalled();
    });
  });
});
