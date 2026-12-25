import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Harness from './DrawerPopupsHarness.svelte';

/**
 * Browsers run the pending microtasks, and so the Svelte effects, between the listeners of a real
 * key press. Events dispatched by a script don't, which hides the order of the listeners.
 */
const flushBetweenListeners = () => flushSync();

describe('Escape with a popup open in a drawer', () => {
  beforeEach(() => {
    cleanup();
    document.documentElement.addEventListener('keydown', flushBetweenListeners);
  });

  afterEach(() => {
    document.documentElement.removeEventListener('keydown', flushBetweenListeners);
  });

  it.each(['Vehicle', 'Category', 'Date'])(
    'closes only the popup of "%s", then the drawer',
    async (name) => {
      const user = userEvent.setup();
      const onClose = vi.fn();
      render(Harness, { props: { onClose } });
      // The drawer focuses its first field when it opens
      await waitFor(() => expect(screen.getByLabelText('Vehicle')).toHaveFocus());
      const trigger =
        name === 'Date'
          ? screen.getByRole('button', { name: 'Date' })
          : screen.getByLabelText<HTMLElement>(name);

      trigger.focus();
      await user.keyboard('{Enter}');
      await waitFor(() => expect(trigger).toHaveAttribute('data-state', 'open'));
      if (name === 'Vehicle') {
        await waitFor(() => expect(screen.getByPlaceholderText('Search…')).toHaveFocus());
      }

      await user.keyboard('{Escape}');
      await waitFor(() => expect(trigger).toHaveAttribute('data-state', 'closed'));
      expect(onClose).not.toHaveBeenCalled();
      await waitFor(() => expect(trigger).toHaveFocus());

      await user.keyboard('{Escape}');
      expect(onClose).toHaveBeenCalledOnce();
    }
  );

  it('dismisses only the quick add panel, then the drawer', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    const onDismiss = vi.fn();
    const { rerender } = render(Harness, { props: { onClose, onDismiss, quickAddOpen: true } });
    screen.getByLabelText('Name').focus();

    await user.keyboard('{Escape}');
    expect(onDismiss).toHaveBeenCalledOnce();
    expect(onClose).not.toHaveBeenCalled();

    await rerender({ quickAddOpen: false });
    await user.keyboard('{Escape}');
    expect(onDismiss).toHaveBeenCalledOnce();
    expect(onClose).toHaveBeenCalledOnce();
  });
});
