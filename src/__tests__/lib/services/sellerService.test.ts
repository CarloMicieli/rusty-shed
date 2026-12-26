import { beforeEach, describe, expect, it, vi } from 'vitest';

const { commandMocks, adapterMocks } = vi.hoisted(() => ({
  commandMocks: {
    getSellers: vi.fn(),
    getSellerById: vi.fn(),
    createSeller: vi.fn(),
    updateSeller: vi.fn(),
    deleteSeller: vi.fn()
  },
  adapterMocks: {
    mapSellerToForm: vi.fn(),
    mapFormToCreatePayload: vi.fn(),
    mapFormToUpdatePayload: vi.fn()
  }
}));

import { commandErrors } from '../../mocks/command-errors';

vi.mock('#lib/bindings.ts', () => ({
  commands: commandMocks
}));

vi.mock('#lib/services/sellerAdapter.ts', () => ({
  __esModule: true,
  default: adapterMocks
}));

import {
  getSellers,
  getSellerById,
  createSeller,
  updateSeller,
  deleteSeller
} from '#lib/services/sellerService.ts';

describe('sellerService', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('getSellers', () => {
    it('maps the sellers to form rows', async () => {
      commandMocks.getSellers.mockResolvedValueOnce([{ id: 's-1' }, { id: 's-2' }]);
      adapterMocks.mapSellerToForm.mockImplementation((row) => ({
        id: row.id,
        name: `seller-${row.id}`
      }));

      const result = await getSellers();

      expect(result).toEqual({
        ok: true,
        data: [
          { id: 's-1', name: 'seller-s-1' },
          { id: 's-2', name: 'seller-s-2' }
        ]
      });
    });

    it.each(commandErrors)('returns the failure %o', async (error, kind, message) => {
      commandMocks.getSellers.mockRejectedValueOnce(error);

      expect(await getSellers()).toMatchObject({
        ok: false,
        error: { kind, message, errorId: expect.any(String) }
      });
    });
  });

  describe('getSellerById', () => {
    it('returns mapped seller and null when backend returns no row', async () => {
      commandMocks.getSellerById.mockResolvedValueOnce({ id: 's-1' });
      adapterMocks.mapSellerToForm.mockReturnValueOnce({ id: 's-1', name: 'seller-s-1' });

      const found = await getSellerById('s-1');
      expect(found).toEqual({ ok: true, data: { id: 's-1', name: 'seller-s-1' } });

      commandMocks.getSellerById.mockResolvedValueOnce(null);
      const missing = await getSellerById('missing');
      expect(missing).toEqual({ ok: true, data: null });
    });
  });

  describe('createSeller and updateSeller', () => {
    it('maps create/update payloads and rows', async () => {
      const form = { name: 'Shop', sellerType: 'SHOP' };
      adapterMocks.mapFormToCreatePayload.mockReturnValueOnce({ payload: 'create' });
      commandMocks.createSeller.mockResolvedValueOnce({ id: 'created' });
      adapterMocks.mapSellerToForm.mockReturnValueOnce({ id: 'created', name: 'Created' });

      const created = await createSeller(form as never);
      expect(adapterMocks.mapFormToCreatePayload).toHaveBeenCalledWith(form);
      expect(commandMocks.createSeller).toHaveBeenCalledWith({ payload: 'create' });
      expect(created).toEqual({ ok: true, data: { id: 'created', name: 'Created' } });

      adapterMocks.mapFormToUpdatePayload.mockReturnValueOnce({ payload: 'update' });
      commandMocks.updateSeller.mockResolvedValueOnce({ id: 'updated' });
      adapterMocks.mapSellerToForm.mockReturnValueOnce({ id: 'updated', name: 'Updated' });

      const updated = await updateSeller(form as never);
      expect(adapterMocks.mapFormToUpdatePayload).toHaveBeenCalledWith(form);
      expect(commandMocks.updateSeller).toHaveBeenCalledWith({ payload: 'update' });
      expect(updated).toEqual({ ok: true, data: { id: 'updated', name: 'Updated' } });
    });

    it('returns normalized errors for create/update failures', async () => {
      commandMocks.createSeller.mockRejectedValueOnce('');
      expect(await createSeller({} as never)).toEqual({
        ok: false,
        error: { kind: 'unknown', message: 'An unexpected error occurred', retryable: false }
      });

      commandMocks.updateSeller.mockRejectedValueOnce({
        NotFound: { message: 'missing', error_id: 'e-1' }
      });
      expect(await updateSeller({} as never)).toMatchObject({
        ok: false,
        error: { kind: 'not_found', message: 'missing', errorId: 'e-1' }
      });
    });
  });

  describe('deleteSeller', () => {
    it('returns ok on success and error on failure', async () => {
      commandMocks.deleteSeller.mockResolvedValueOnce(null);
      expect(await deleteSeller('s-1')).toEqual({ ok: true, data: null });

      commandMocks.deleteSeller.mockRejectedValueOnce({
        PermissionDenied: { message: 'denied', error_id: 'e-2' }
      });
      expect(await deleteSeller('s-2')).toMatchObject({
        ok: false,
        error: { kind: 'permission_denied', message: 'denied', errorId: 'e-2' }
      });
    });
  });
});
