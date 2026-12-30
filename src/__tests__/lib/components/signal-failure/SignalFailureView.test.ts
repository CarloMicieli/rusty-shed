import { fireEvent, render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
import DatabaseFailureView from '#lib/components/signal-failure/DatabaseFailureView.svelte';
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

it('tells where a damaged database is, and how to restore a backup', async () => {
  const onReset = vi.fn();
  const failure = { path: '/data/database.sqlite', reason: 'file is not a database' };
  render(DatabaseFailureView, { failure, errorId: 'ERR-1234-A', onReset });

  expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(m.signal_failure_headline());
  expect(screen.getByText(m.database_failure_subtext())).toBeInTheDocument();
  expect(screen.queryByText(m.signal_failure_subtext())).not.toBeInTheDocument();
  expect(screen.getByText(failure.path)).toBeInTheDocument();
  expect(screen.getByText(failure.reason)).toBeInTheDocument();
  expect(screen.getAllByRole('listitem')).toHaveLength(4);
  expect(screen.getByText(/Settings > Data Management, choose “Import data”/)).toBeInTheDocument();

  await fireEvent.click(screen.getByRole('button', { name: m.signal_failure_action_reset() }));
  expect(onReset).toHaveBeenCalledOnce();
});
