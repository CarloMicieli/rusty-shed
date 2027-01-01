import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';
import DrawerFormHarness from './DrawerFormHarness.svelte';

const save = () => screen.getByRole('button', { name: 'Save' });

describe('DrawerForm', () => {
  beforeEach(() => cleanup());

  it('goes to the first wrong field, also above the form, and then saves', async () => {
    const user = userEvent.setup();
    const onSave = vi.fn().mockResolvedValue(true);
    render(DrawerFormHarness, { onSave });

    await user.click(save());
    await waitFor(() => expect(screen.getByLabelText('Shared')).toHaveFocus());

    await user.keyboard('Both');
    await user.click(save());
    await waitFor(() => expect(screen.getByLabelText('Name')).toHaveFocus());
    expect(onSave).not.toHaveBeenCalled();

    await user.keyboard('One');
    await user.click(save());
    expect(onSave).toHaveBeenCalledOnce();
  });

  it('is submitted by the button of its own footer, which lets Enter do the same', () => {
    render(DrawerFormHarness, { onSave: vi.fn() });
    const form = screen.getByLabelText('Name').closest('form');
    expect(save()).toHaveAttribute('type', 'submit');
    expect(save()).toHaveAttribute('form', form?.id);
    expect(form?.id).toBeTruthy();
  });

  it('shows that it is loading, and lets the user try again', async () => {
    const onRetry = vi.fn();
    const { rerender } = render(DrawerFormHarness, { onSave: vi.fn(), onRetry, isLoading: true });
    expect(screen.queryByLabelText('Name')).not.toBeInTheDocument();

    await rerender({ isLoading: false, hasFailed: true });
    await fireEvent.click(screen.getByRole('button', { name: m.maintenance_error_retry() }));
    expect(onRetry).toHaveBeenCalledOnce();
    expect(screen.queryByLabelText('Name')).not.toBeInTheDocument();

    await rerender({ hasFailed: false });
    expect(screen.getByLabelText('Name')).toBeInTheDocument();
  });
});
