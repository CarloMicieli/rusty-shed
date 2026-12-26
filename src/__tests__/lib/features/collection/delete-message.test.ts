import { beforeEach, expect, it, vi } from 'vitest';

const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));

import { showDeleteResult } from '#lib/features/collection/utils/delete-message.ts';
import type { ErrorKind } from '#lib/shared/domain/index.ts';

const failure = (kind: ErrorKind) => ({
  ok: false as const,
  error: { kind, message: 'locked', retryable: false }
});

beforeEach(() => {
  vi.clearAllMocks();
});

it('tells that the model was deleted', () => {
  showDeleteResult({ ok: true, data: '1' });
  expect(toaster.success).toHaveBeenCalledExactlyOnceWith('Item removed from collection');
});

it.each([
  ['not_found', 'Item not found'],
  ['database', 'Failed to remove item: locked']
] as const)('explains a failure of kind %s', (kind, message) => {
  showDeleteResult(failure(kind));
  expect(toaster.error).toHaveBeenCalledExactlyOnceWith(message);
});
