import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import QuickAddDrawer from '#lib/features/quick-add/QuickAddDrawer.svelte';

describe('EntityFormFullMode', () => {
  it.each([{ target: 'manufacturer' }, { target: 'seller' }] as const)(
    'only offers the $target fields that are saved',
    ({ target }) => {
      render(QuickAddDrawer, {
        props: {
          target,
          existingNames: [],
          onSuccess: vi.fn(),
          onClose: vi.fn()
        }
      });

      expect(screen.getAllByRole('textbox')).toEqual([
        screen.getByLabelText('Name *'),
        screen.getByLabelText('Website')
      ]);
      expect(screen.getByRole('button', { name: 'Country' })).toBeInTheDocument();
    }
  );
});
