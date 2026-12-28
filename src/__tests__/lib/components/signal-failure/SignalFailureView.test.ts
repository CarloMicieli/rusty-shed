import { render, screen } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import SignalFailureView from '#lib/components/signal-failure/SignalFailureView.svelte';
import * as m from '#lib/paraglide/messages.js';

it('shows the details in the text colour of the theme', () => {
  const { container } = render(SignalFailureView, { errorId: 'ERR-1234-A', moduleLabel: 'Depot' });

  for (const text of ['ERR-1234-A', 'Depot', m.signal_failure_status_value()]) {
    expect(screen.getByText(text).classList).toContain('text-foreground');
  }
  // White can't be read on the light theme
  expect(container.innerHTML).not.toContain('text-white');
});
