import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { ImportPreviewResponse, RecordCounts } from '#lib/bindings.ts';
import ImportPreview from '#lib/features/backup/import/components/ImportPreview.svelte';
import ImportReport from '#lib/features/backup/import/components/ImportReport.svelte';
import { recordCountLines, totalRecords } from '#lib/features/backup/import/utils/record-counts.ts';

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
  spareProducts: 0,
  prototypes: 0,
  liveries: 0,
  formationCategories: 0,
  trainFormations: 0,
  wishlists: 0,
  decoders: 0,
  decoderPurchases: 0,
  digitalRollingStocks: 0,
  budget: 0,
  extraBudgets: 0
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
    spareProducts: [],
    trainFormations: [],
    wishlists: [],
    decoders: [],
    decoderPurchases: [],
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

  it('lists the models that share a product code apart from the other warnings', () => {
    render(ImportPreview, {
      props: {
        preview: {
          ...preview,
          warnings: [
            { code: 'repeated_model', message: 'raw', context: 'ACME 50049: Coach' },
            { code: 'shared_product_code', message: 'raw', context: 'ACME 51050: Coach / Van' }
          ]
        }
      }
    });

    expect(screen.getByRole('heading', { name: /Models listed more than once/ })).toBeVisible();
    expect(screen.getByText('ACME 50049: Coach')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: /Different models with the same/ })).toBeVisible();
    expect(screen.getByText('ACME 51050: Coach / Van')).toBeInTheDocument();
    expect(screen.queryByText('raw')).not.toBeInTheDocument();
    expect(screen.queryByRole('heading', { name: /^Warnings/ })).not.toBeInTheDocument();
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
          issues: [],
          durationMs: 1500
        }
      }
    });

    expect(screen.getByRole('heading', { name: 'Import Complete' })).toBeInTheDocument();
    expect(screen.getByText('5')).toBeInTheDocument();
    expect(screen.getByText('a.png')).toBeInTheDocument();
  });

  it('lists what was left out and why', () => {
    render(ImportReport, {
      props: {
        result: {
          sessionId: 's1',
          status: 'successWithWarnings',
          added: none,
          skipped: none,
          imagesImported: 0,
          imagesFailed: [],
          warnings: [],
          issues: [
            {
              recordType: 'railwayModels',
              record: 'ACME 60100',
              reason: 'invalidValue',
              detail: 'H1'
            },
            { recordType: 'purchases', record: 'ACME 60101', reason: 'missingValue', detail: null }
          ],
          durationMs: 1500
        }
      }
    });

    expect(screen.getByRole('heading', { name: /Not imported/ })).toBeInTheDocument();
    expect(screen.getByText('Models: ACME 60100')).toBeInTheDocument();
    expect(screen.getByText('Left out: a value is not allowed (H1)')).toBeInTheDocument();
    expect(screen.getByText('Purchases: ACME 60101')).toBeInTheDocument();
    expect(screen.getByText('Left out: a required value is missing')).toBeInTheDocument();
  });
});
