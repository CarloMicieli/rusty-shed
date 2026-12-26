import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { CollectionItemView, RailwayModelView } from '#lib/bindings.ts';

const mockedGoto = vi.hoisted(() => vi.fn());

const mockCommands = vi.hoisted(() => ({
  searchRailwayModels: vi.fn(),
  getRailwayModelById: vi.fn()
}));

const mockCollectionState = vi.hoisted(() => ({
  items: [] as CollectionItemView[]
}));

vi.mock('$app/navigation', () => ({
  goto: mockedGoto
}));

vi.mock('#lib/paraglide/messages.js', () => ({
  app_search_placeholder: () => 'app_search_placeholder',
  app_search_instruction: () => 'app_search_instruction',
  app_search_mobile_placeholder: () => 'app_search_mobile_placeholder',
  app_search_no_results: () => 'No results found'
}));

vi.mock('#lib/paraglide/runtime.js', () => ({
  getLocale: vi.fn(() => 'en')
}));

vi.mock('#lib/bindings.ts', () => ({
  commands: mockCommands
}));

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => mockCollectionState
}));

import SearchBar from '#lib/components/SearchBar.svelte';

function makeModelView(overrides: Partial<RailwayModelView> = {}): RailwayModelView {
  return {
    id: 'rm-1',
    manufacturer: {
      manufacturerId: 'manufacturer-1',
      display: 'Roco'
    },
    productCode: 'R1234',
    description: 'BR 101 Red',
    descriptionLang: 'en',
    details: null,
    detailsLang: null,
    powerMethod: 'DC',
    scale: 'H0',
    epoch: 'IV',
    category: 'LOCOMOTIVES',
    deliveryDate: null,
    availabilityStatus: null,
    metadata: {
      version: 1,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z'
    },
    rollingStock: [],
    ...overrides
  };
}

describe('SearchBar', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.useFakeTimers();

    mockCollectionState.items = [];
    mockCommands.searchRailwayModels.mockResolvedValue([]);
    mockCommands.getRailwayModelById.mockResolvedValue(null);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('does not run search for queries shorter than 2 characters', async () => {
    render(SearchBar);

    const input = screen.getByPlaceholderText('app_search_placeholder');
    await fireEvent.input(input, { target: { value: 'a' } });

    vi.advanceTimersByTime(350);

    await Promise.resolve();

    expect(mockCommands.searchRailwayModels).not.toHaveBeenCalled();
  });

  it('debounces input and searches only with the latest query', async () => {
    render(SearchBar);

    const input = screen.getByPlaceholderText('app_search_placeholder');

    await fireEvent.input(input, { target: { value: 'br' } });
    await fireEvent.input(input, { target: { value: 'br 101' } });

    vi.advanceTimersByTime(299);
    expect(mockCommands.searchRailwayModels).not.toHaveBeenCalled();

    vi.advanceTimersByTime(1);

    await waitFor(() => {
      expect(mockCommands.searchRailwayModels).toHaveBeenCalledTimes(1);
      expect(mockCommands.searchRailwayModels).toHaveBeenCalledWith({ query: 'br 101' });
    });
  });

  it('ignores an older search response after the query changes', async () => {
    let resolveOldSearch: ((ids: string[]) => void) | undefined;
    mockCommands.searchRailwayModels.mockImplementation(({ query }: { query: string }) => {
      if (query === 'old') {
        return new Promise<string[]>((resolve) => {
          resolveOldSearch = resolve;
        });
      }
      return Promise.resolve(['rm-new']);
    });
    mockCommands.getRailwayModelById.mockResolvedValue(
      makeModelView({ id: 'rm-new', description: 'Newest result' })
    );

    render(SearchBar);
    const input = screen.getByPlaceholderText('app_search_placeholder');

    await fireEvent.input(input, { target: { value: 'old' } });
    vi.advanceTimersByTime(300);
    await Promise.resolve();

    await fireEvent.input(input, { target: { value: 'new' } });
    vi.advanceTimersByTime(300);

    expect(await screen.findByText('Newest result')).toBeInTheDocument();

    resolveOldSearch?.(['rm-old']);
    await Promise.resolve();

    expect(screen.queryByText('Old result')).not.toBeInTheDocument();
  });

  it('navigates to full search page when Enter is pressed with valid query', async () => {
    render(SearchBar);

    const input = screen.getByPlaceholderText('app_search_placeholder');
    await fireEvent.input(input, { target: { value: '  br 101  ' } });
    await fireEvent.keyDown(input, { key: 'Enter' });

    expect(mockedGoto).toHaveBeenCalledWith('/search?q=br%20101');
  });

  it('shows no-results state when backend search returns error status', async () => {
    mockCommands.searchRailwayModels.mockRejectedValue(new Error('boom'));

    render(SearchBar);

    const input = screen.getByPlaceholderText('app_search_placeholder');
    await fireEvent.input(input, { target: { value: 'steam' } });

    vi.advanceTimersByTime(300);

    expect(await screen.findByText('No results found')).toBeInTheDocument();
    expect(mockCommands.getRailwayModelById).not.toHaveBeenCalled();
  });

  it('opens matching collection detail when a search result is selected', async () => {
    const modelId = 'rm-88';

    mockCollectionState.items = [
      {
        id: 'trn:collection-item:55555555-5555-5555-5555-555555555555',
        collectionId: 'collection-1',
        railwayModel: {
          railwayModelId: modelId,
          productCode: 'R88',
          manufacturer: 'Roco',
          description: 'BR 88',
          category: 'Locomotive',
          railcarType: null,
          serviceLevel: null,
          scale: 'H0',
          epoch: 'IV',
          gauge: 'Standard',
          powerMethod: 'DC'
        },
        metadata: {
          version: 1,
          createdAt: '2026-01-01T00:00:00Z',
          updatedAt: '2026-01-01T00:00:00Z'
        },
        customLabel: null,
        itemCondition: null,
        purchase: null,
        ownershipStatus: 'Owned',
        rollingStocks: []
      }
    ] as unknown as CollectionItemView[];

    mockCommands.searchRailwayModels.mockResolvedValue([modelId]);
    mockCommands.getRailwayModelById.mockResolvedValue(
      makeModelView({ id: modelId, description: 'BR 88', productCode: 'R88' })
    );

    const assignSpy = vi.spyOn(window.location, 'assign').mockImplementation(() => undefined);

    render(SearchBar);

    const input = screen.getByPlaceholderText('app_search_placeholder');
    await fireEvent.input(input, { target: { value: 'br 88' } });

    vi.advanceTimersByTime(300);

    const resultButton = await screen.findByRole('button', { name: /br 88/i });
    await fireEvent.click(resultButton);

    expect(assignSpy).toHaveBeenCalledWith('/collection/55555555-5555-5555-5555-555555555555');
    expect(input).toHaveValue('');

    assignSpy.mockRestore();
  });
});
