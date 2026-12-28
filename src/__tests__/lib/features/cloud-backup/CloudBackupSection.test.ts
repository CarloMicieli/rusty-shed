import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({}) as ReturnType<typeof import('./fixtures').makeCommands>);
const toaster = vi.hoisted(() => ({ success: vi.fn() }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn().mockResolvedValue(vi.fn()) }));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));

import CloudBackupHarness from './CloudBackupHarness.svelte';
import { account, answerWith, backup, failure, makeCommands, offline } from './fixtures';

Object.assign(commands, makeCommands());

const show = () => render(CloudBackupHarness);
const button = (name: string) => screen.findByRole('button', { name });

async function confirmRestore(word = 'RESTORE') {
  await fireEvent.click(await button('Restore'));
  await fireEvent.input(await screen.findByRole('textbox'), { target: { value: word } });
  return screen.getAllByText('Restore').at(-1)!.closest('button')!;
}

describe('CloudBackupSection', () => {
  beforeEach(() => {
    answerWith(commands);
    toaster.success.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('offers only to connect while no account is connected', async () => {
    commands.cloudBackupGetConnectionStatus.mockResolvedValue(account(null));
    commands.cloudBackupConnectGoogle.mockResolvedValue(account());
    show();
    expect(screen.queryByRole('button', { name: 'Sync Now' })).not.toBeInTheDocument();

    await fireEvent.click(await button('Connect Google Drive'));
    expect(await screen.findByText('Connected as person@example.com')).toBeInTheDocument();
  });

  it('shows the account and the last backup, and disconnects', async () => {
    show();
    expect(await screen.findByText('Connected as person@example.com')).toBeInTheDocument();
    expect(screen.getByText('Never synced')).toBeInTheDocument();
    await fireEvent.click(await button('Disconnect'));
    expect(await button('Connect Google Drive')).toBeInTheDocument();
  });

  it('backs up, and says when it is done', async () => {
    commands.cloudBackupSyncNow.mockResolvedValue(backup('b2'));
    show();
    const backUp = await button('Sync Now');
    await waitFor(() => expect(backUp).toBeEnabled());
    await fireEvent.click(backUp);
    await waitFor(() => expect(toaster.success).toHaveBeenCalledOnce());
    expect(await screen.findByText(/^Last sync/)).toBeInTheDocument();
  });

  it('does not back up while offline', async () => {
    commands.cloudBackupCheckConnectivity.mockResolvedValue(offline);
    show();
    expect(await screen.findByText('Offline')).toBeInTheDocument();
    expect(await button('Sync Now')).toBeDisabled();
  });

  it('says why an action failed, until it is dismissed', async () => {
    commands.cloudBackupSyncNow.mockRejectedValue({
      BusinessRule: { message: 'OAuth rejected', error_id: 'e-1' }
    });
    show();
    const backUp = await button('Sync Now');
    await waitFor(() => expect(backUp).toBeEnabled());
    await fireEvent.click(backUp);
    expect(await screen.findByRole('alert')).toHaveTextContent('OAuth rejected');
    expect(toaster.success).not.toHaveBeenCalled();

    await fireEvent.click(await button('Dismiss'));
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('tries again to load the account', async () => {
    commands.cloudBackupGetConnectionStatus.mockRejectedValueOnce(failure);
    show();
    expect(await screen.findByRole('alert')).toHaveTextContent(
      "The database can't be read or changed."
    );
    await fireEvent.click(screen.getByRole('alert').querySelector('button')!);
    expect(await screen.findByText('Connected as person@example.com')).toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('restores a backup after the word is typed', async () => {
    show();
    const submit = await confirmRestore();
    expect(screen.getByRole('alertdialog')).toHaveTextContent('Backup b1');
    await fireEvent.click(submit);
    await waitFor(() => expect(toaster.success).toHaveBeenCalledOnce());
    expect(commands.cloudBackupRestore).toHaveBeenCalledOnce();
  });

  it('does not restore after another word', async () => {
    show();
    expect(await confirmRestore('wrong')).toBeDisabled();
  });

  it('keeps the dialog open and says why a restore failed', async () => {
    commands.cloudBackupRestore.mockRejectedValue(failure);
    show();
    await fireEvent.click(await confirmRestore());
    expect(await screen.findByText("The database can't be read or changed.")).toBeInTheDocument();
    expect(screen.getByRole('alertdialog')).toBeInTheDocument();
    expect(toaster.success).not.toHaveBeenCalled();
  });
});
