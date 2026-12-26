import { beforeEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import CollectionValue from '#lib/features/dashboard/components/CollectionValue.svelte';

const props = { value: { amount: 984000, currency: 'EUR' as const } };

describe('CollectionValue', () => {
  beforeEach(() => {
    cleanup();
    localStorage.clear();
  });

  it('hides the amount, remembers that, and shows it again', async () => {
    const { unmount } = render(CollectionValue, { props });
    expect(screen.getByText(/9.840/)).toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'Hide value' }));
    expect(screen.queryByText(/9.840/)).not.toBeInTheDocument();
    unmount();

    render(CollectionValue, { props });
    expect(screen.queryByText(/9.840/)).not.toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'Show value' }));
    expect(screen.getByText(/9.840/)).toBeInTheDocument();
  });

  it('has nothing to hide when there is no value', () => {
    render(CollectionValue, { props: { value: null } });
    expect(screen.queryByRole('button')).not.toBeInTheDocument();
  });
});
