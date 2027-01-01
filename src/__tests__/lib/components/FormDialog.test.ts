import type { BeforeNavigate } from '$app/navigation';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));

import { holdNavigation } from '#lib/navigation-guard.ts';
import FormDialogHarness from './FormDialogHarness.svelte';

const question = () => screen.queryByRole('alertdialog');

function setup(isBusy = false) {
  const onClose = vi.fn();
  render(FormDialogHarness, { onClose, isBusy });
  return { onClose, user: userEvent.setup({ pointerEventsCheck: 0 }) };
}

describe('FormDialog', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  it('closes at once without changes', async () => {
    const { onClose, user } = setup();
    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onClose).toHaveBeenCalledOnce();
    expect(question()).not.toBeInTheDocument();
  });

  it.each([
    [
      'Cancel',
      (user: ReturnType<typeof userEvent.setup>) => user.click(screen.getByText('Cancel'))
    ],
    ['Escape', (user: ReturnType<typeof userEvent.setup>) => user.keyboard('{Escape}')],
    [
      'the close button',
      (user: ReturnType<typeof userEvent.setup>) =>
        user.click(screen.getByRole('button', { name: 'Close' }))
    ]
  ])('asks about what was typed on %s, and keeps it', async (_way, close) => {
    const { onClose, user } = setup();
    await user.type(screen.getByLabelText('Text'), 'abc');
    await close(user);

    await waitFor(() => expect(question()).toBeInTheDocument());
    expect(onClose).not.toHaveBeenCalled();

    await user.click(screen.getByRole('button', { name: 'Keep editing' }));
    await waitFor(() => expect(question()).not.toBeInTheDocument());
    expect(screen.getByLabelText('Text')).toHaveValue('abc');
    expect(onClose).not.toHaveBeenCalled();
  });

  it('answers the question with Escape without closing the form', async () => {
    const { onClose, user } = setup();
    await user.type(screen.getByLabelText('Text'), 'abc');
    await user.keyboard('{Escape}');
    await waitFor(() => expect(question()).toBeInTheDocument());

    await user.keyboard('{Escape}');
    await waitFor(() => expect(question()).not.toBeInTheDocument());
    expect(screen.getByLabelText('Text')).toHaveValue('abc');
    expect(onClose).not.toHaveBeenCalled();
  });

  it('closes when the changes are discarded', async () => {
    const { onClose, user } = setup();
    await user.type(screen.getByLabelText('Text'), 'abc');
    await user.click(screen.getByText('Cancel'));
    await user.click(await screen.findByRole('button', { name: 'Discard' }));

    expect(onClose).toHaveBeenCalledOnce();
    await waitFor(() => expect(screen.queryByLabelText('Text')).not.toBeInTheDocument());
    expect(question()).not.toBeInTheDocument();
  });

  it('stays open while it saves', async () => {
    const { onClose, user } = setup(true);
    await user.keyboard('{Escape}');
    await user.click(screen.getByText('Cancel'));
    expect(onClose).not.toHaveBeenCalled();
  });

  it('asks before the page is left, and then leaves it', async () => {
    const { onClose, user } = setup();
    await user.type(screen.getByLabelText('Text'), 'abc');
    const url = new URL('http://localhost/wishlists');
    const cancel = vi.fn();
    const navigation = { type: 'link', willUnload: false, to: { url }, cancel };

    expect(holdNavigation(navigation as unknown as BeforeNavigate)).toBe(true);
    expect(cancel).toHaveBeenCalledOnce();
    await user.click(await screen.findByRole('button', { name: 'Discard' }));

    expect(onClose).toHaveBeenCalledOnce();
    await waitFor(() => expect(goto).toHaveBeenCalledWith(url));
  });
});
