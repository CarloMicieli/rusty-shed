import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import QuickAddEntityForm from '$lib/features/quick-add/QuickAddEntityForm.svelte';

describe('EntityFormFullMode', () => {
  it.each([
    { target: 'manufacturer', mode: 'FULL' },
    { target: 'manufacturer', mode: 'QUICK' },
    { target: 'seller', mode: 'FULL' },
    { target: 'seller', mode: 'QUICK' }
  ] as const)('only offers the $target fields that are saved in $mode mode', ({ target, mode }) => {
    render(QuickAddEntityForm, {
      props: {
        target,
        mode,
        existingNames: [],
        onSuccess: vi.fn(),
        onCancel: vi.fn()
      }
    });

    expect(screen.getAllByRole('textbox')).toEqual([
      screen.getByLabelText('Name'),
      screen.getByLabelText('Website')
    ]);
    expect(screen.getByRole('button', { name: 'Country' })).toBeInTheDocument();
  });
});
