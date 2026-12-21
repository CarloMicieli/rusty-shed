import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { ImportPreviewResponse, RecordCounts } from '$lib/bindings';
import ImportPreview from '$lib/features/import/components/ImportPreview.svelte';
import ImportReport from '$lib/features/import/components/ImportReport.svelte';
import { recordCountLines, totalRecords } from '$lib/features/import/utils/record-counts';

const none: RecordCounts = {
  manufacturers: 0,
  railwayCompanies: 0,
  railwayModels: 0,
  collectionItems: 0,
  ownedRollingStocks: 0,
  sellers: 0,
  maintenanceCards: 0,
  trackProducts: 0,
  trackInventories: 0,
  sceneryProducts: 0,
  publications: 0,
  sceneryInventories: 0,
  prototypes: 0,
  formationCategories: 0,
  trainFormations: 0,
  wishlists: 0,
  decoders: 0,
  digitalRollingStocks: 0
};

const preview: ImportPreviewResponse = {
  sessionId: 's1',
  totalRecords: { ...none, railwayModels: 5 },
  newRecords: { ...none, railwayModels: 3 },
  duplicateRecords: { ...none, railwayModels: 2 },
  duplicateDetails: {
    manufacturers: [],
    railwayModels: ['ACME 60100', 'ACME 60101'],
    collectionItems: [],
    sellers: [],
    trackProducts: [],
    trackInventories: [],
    sceneryProducts: [],
    publications: [],
    sceneryInventories: [],
    trainFormations: [],
    wishlists: [],
    decoders: [],
    digitalRollingStocks: []
  },
  errors: [],
  warnings: [
    { code: 'W', message: 'Image not found' },
    { code: 'W', message: 'Image not found' }
  ],
  canImport: true
};

describe('record counts', () => {
  it('lists only the kinds present and adds up all of them', () => {
    const counts = { ...none, railwayModels: 2, maintenanceCards: 1, wishlists: 4 };
    expect(recordCountLines(counts).map(({ key }) => key)).toEqual([
      'railwayModels',
      'wishlists',
      'maintenanceCards'
    ]);
    expect(totalRecords(counts)).toBe(7);
  });
});

describe('ImportPreview', () => {
  it('shows new and duplicate records, and repeated warnings', () => {
    render(ImportPreview, { props: { preview } });

    expect(screen.getByRole('heading', { name: 'New Records' })).toBeInTheDocument();
    expect(screen.getByText('ACME 60100')).toBeInTheDocument();
    expect(screen.getAllByText('Image not found')).toHaveLength(2);
    expect(screen.getByRole('button', { name: 'Confirm Import' })).toBeEnabled();
  });

  it('blocks the import when the archive has errors', () => {
    render(ImportPreview, {
      props: {
        preview: {
          ...preview,
          errors: [{ code: 'E', message: 'Bad scale', path: 'models[0]' }],
          canImport: false
        }
      }
    });

    expect(screen.getByText('Bad scale')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Confirm Import' })).toBeDisabled();
  });
});

describe('ImportReport', () => {
  it('sums up what was added and the images that failed', () => {
    render(ImportReport, {
      props: {
        result: {
          sessionId: 's1',
          status: 'successWithWarnings',
          added: { ...none, railwayModels: 3, maintenanceCards: 2 },
          skipped: none,
          imagesImported: 7,
          imagesFailed: [{ filename: 'a.png', reason: 'Too large' }],
          warnings: [],
          durationMs: 1500
        }
      }
    });

    expect(screen.getByRole('heading', { name: 'Import Complete' })).toBeInTheDocument();
    expect(screen.getByText('5')).toBeInTheDocument();
    expect(screen.getByText('a.png')).toBeInTheDocument();
  });
});
