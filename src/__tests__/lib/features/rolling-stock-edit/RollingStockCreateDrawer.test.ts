import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { coach, e656, makePrototype } from '../prototypes/fixtures';

const commands = vi.hoisted(() => ({
  addRollingStockToModel: vi.fn(),
  getCouplerTypes: vi.fn(),
  getLiveries: vi.fn(),
  getPrototypes: vi.fn(),
  setRollingStockCoupler: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../../../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));

import { enhance } from '$app/forms';
import RollingStockCreateDrawer from '#lib/features/rolling-stock-edit/components/RollingStockCreateDrawer.svelte';

/** Hands submissions to superforms, as SvelteKit does; the shared mock ignores them */
function handleSubmissions() {
  vi.mocked(enhance).mockImplementation((form: HTMLFormElement, submit) => {
    const handle = (event: SubmitEvent) => {
      event.preventDefault();
      void submit?.({
        action: new URL('http://localhost/'),
        formData: new FormData(form),
        formElement: form,
        controller: new AbortController(),
        submitter: event.submitter,
        cancel: () => {}
      });
    };
    form.addEventListener('submit', handle);
    return { destroy: vi.fn(() => form.removeEventListener('submit', handle)) };
  });
}

const dummy = makePrototype({
  ...e656,
  id: 'trn:prototype:dummy',
  seriesCode: 'E.999',
  defaultIsDummy: true
});

function renderDrawer() {
  const onClose = vi.fn();
  const onCreated = vi.fn();
  render(RollingStockCreateDrawer, {
    open: true,
    railwayModelId: 'model-1',
    onClose,
    onCreated
  });
  return { onClose, onCreated, user: userEvent.setup() };
}

const save = () => screen.getByRole('button', { name: 'Save' });

async function choosePrototype(user: ReturnType<typeof userEvent.setup>, name: RegExp) {
  await user.click(screen.getByLabelText(/^Prototype/));
  await user.click(await screen.findByRole('button', { name }));
}

const added = () => commands.addRollingStockToModel.mock.calls[0][0].rollingStock;

describe('RollingStockCreateDrawer', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    handleSubmissions();
    commands.getPrototypes.mockResolvedValue([e656, coach, dummy]);
    commands.getLiveries.mockResolvedValue([]);
    commands.getCouplerTypes.mockResolvedValue([
      { id: 'coupler-362', name: 'Universal', compatible_socket: 'NEM_362' }
    ]);
    commands.addRollingStockToModel.mockResolvedValue({
      rollingStockId: 'rs-1',
      ownedRollingStockId: 'owned-1'
    });
    commands.setRollingStockCoupler.mockResolvedValue(null);
  });

  it('needs a prototype, and saves what was left empty as unknown', async () => {
    const { onClose, onCreated, user } = renderDrawer();
    expect(save()).toBeDisabled();

    await choosePrototype(user, /E\.656/);
    await user.type(screen.getByLabelText(/Road Number/i), 'E.656 001');
    await user.click(save());

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(onCreated).toHaveBeenCalledExactlyOnceWith('rs-1');
    expect(commands.addRollingStockToModel).toHaveBeenCalledExactlyOnceWith({
      railwayModelId: 'model-1',
      rollingStock: {
        prototype: { kind: 'existing', id: e656.id },
        livery: null,
        rollingStockType: null,
        serviceLevel: null,
        friendlyName: null,
        roadNumber: 'E.656 001',
        depot: null,
        isDummy: false,
        control: null,
        dccInterface: null,
        lengthOverBuffers: null,
        technicalSpecifications: {
          minimum_radius: null,
          flywheel_fitted: null,
          sprung_buffers: null,
          body_shell: null,
          chassis: null,
          interior_lights: null,
          lights: null,
          coupling: null
        }
      }
    });
    expect(commands.setRollingStockCoupler).not.toHaveBeenCalled();
  });

  it('takes from the prototype whether the vehicle is a dummy', async () => {
    const { onClose, user } = renderDrawer();
    await choosePrototype(user, /E\.999/);
    await user.click(save());

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(added().isDummy).toBe(true);
  });

  it('stays open with what was typed when the vehicle cannot be added', async () => {
    commands.addRollingStockToModel.mockRejectedValueOnce({
      DatabaseError: { message: 'locked', error_id: 'e1' }
    });
    const { onClose, onCreated, user } = renderDrawer();
    await choosePrototype(user, /E\.656/);
    await user.type(screen.getByLabelText(/Road Number/i), '042');
    await user.click(save());

    expect(await screen.findByText('Failed to add rolling stock')).toBeInTheDocument();
    expect(screen.getByLabelText(/Road Number/i)).toHaveValue('042');
    expect(onClose).not.toHaveBeenCalled();
    expect(onCreated).not.toHaveBeenCalled();
    expect(toaster.success).not.toHaveBeenCalled();
  });
});
