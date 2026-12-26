import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});

import CreateInventoryDialog from '#lib/features/accessories/components/CreateInventoryDialog.svelte';

describe('CreateInventoryDialog', () => {
  beforeEach(() => cleanup());

  it('validates an empty name', async () => {
    render(CreateInventoryDialog, { props: { open: true, title: 'Create', onCreate: vi.fn() } });

    await fireEvent.submit(screen.getByRole('dialog').querySelector('form') as HTMLFormElement);
    expect(screen.getByText('track_inventory_create_validation_name')).toBeInTheDocument();
  });

  it('trims name and description and creates successfully', async () => {
    const onCreate = vi.fn().mockResolvedValue(undefined);
    render(CreateInventoryDialog, { props: { open: true, title: 'Create', onCreate } });

    await fireEvent.input(screen.getByLabelText('track_inventory_create_field_name'), {
      target: { value: '  Main Layout  ' }
    });
    await fireEvent.input(screen.getByLabelText('track_inventory_create_field_description'), {
      target: { value: '  Oval plus sidings  ' }
    });
    await fireEvent.submit(screen.getByRole('dialog').querySelector('form') as HTMLFormElement);

    expect(onCreate).toHaveBeenCalledWith('Main Layout', 'Oval plus sidings');
  });

  it('closes and resets on cancel', async () => {
    const onClose = vi.fn();
    render(CreateInventoryDialog, { props: { open: true, title: 'Create', onClose } });

    await fireEvent.click(screen.getByRole('button', { name: 'dialog_close_button' }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('surfaces create callback failures', async () => {
    const onCreate = vi.fn().mockRejectedValue(new Error('Database write failed'));
    render(CreateInventoryDialog, { props: { open: true, title: 'Create', onCreate } });

    await fireEvent.input(screen.getByLabelText('track_inventory_create_field_name'), {
      target: { value: 'Main Layout' }
    });
    await fireEvent.submit(screen.getByRole('dialog').querySelector('form') as HTMLFormElement);

    expect(await screen.findByText('Database write failed')).toBeInTheDocument();
  });

  it('stays open and shows a failure that the callback returns', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const onCreate = vi.fn().mockResolvedValue({
      ok: false,
      error: { kind: 'database', message: 'Database write failed', retryable: true }
    });
    render(CreateInventoryDialog, { props: { open: true, title: 'Create', onCreate } });

    await fireEvent.input(screen.getByLabelText('track_inventory_create_field_name'), {
      target: { value: 'Main Layout' }
    });
    await fireEvent.submit(screen.getByRole('dialog').querySelector('form') as HTMLFormElement);

    expect(await screen.findByText(/Database write failed/)).toBeInTheDocument();
    expect(screen.getByRole('dialog')).toBeInTheDocument();
  });
});
