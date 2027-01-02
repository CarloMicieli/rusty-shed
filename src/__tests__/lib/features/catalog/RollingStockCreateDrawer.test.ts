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

import RollingStockCreateDrawer from '#lib/features/catalog/components/RollingStockCreateDrawer.svelte';

const dummy = makePrototype({
  ...e656,
  id: 'trn:prototype:dummy',
  seriesCode: 'E.999',
  defaultIsDummy: true
});

function renderDrawer() {
  const onClose = vi.fn();
  const onCreated = vi.fn();
  const { rerender } = render(RollingStockCreateDrawer, {
    open: true,
    railwayModelId: 'model-1',
    onClose,
    onCreated
  });
  return { onClose, onCreated, rerender, user: userEvent.setup() };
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
    await user.click(save());
    const prototype = screen.getByLabelText(/^Prototype/);
    await waitFor(() => expect(prototype).toHaveAccessibleDescription('Choose a prototype'));
    await waitFor(() => expect(prototype).toHaveFocus());
    expect(commands.addRollingStockToModel).not.toHaveBeenCalled();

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

  it('stays open for another vehicle, which only needs its road number', async () => {
    const { onClose, onCreated, user } = renderDrawer();
    const another = screen.getByRole('button', { name: 'Save and add another' });
    // A refused form does not change what Save does
    await user.click(another);
    expect(commands.addRollingStockToModel).not.toHaveBeenCalled();

    await choosePrototype(user, /E\.656/);
    const roadNumber = screen.getByLabelText(/Road Number/i);
    await user.type(roadNumber, '001');
    await user.click(another);
    await waitFor(() => expect(roadNumber).toHaveValue(''));
    await waitFor(() => expect(roadNumber).toHaveFocus());
    expect(onCreated).toHaveBeenCalledOnce();
    expect(onClose).not.toHaveBeenCalled();
    expect(screen.getByLabelText(/^Prototype/)).toHaveTextContent('E.656');

    await user.type(roadNumber, '002');
    await user.click(save());
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(
      commands.addRollingStockToModel.mock.calls.map(([args]) => args.rollingStock)
    ).toMatchObject([
      { prototype: { id: e656.id }, roadNumber: '001' },
      { prototype: { id: e656.id }, roadNumber: '002' }
    ]);
  });

  it('asks nothing when it closes after the last vehicle of a set', async () => {
    const { onClose, rerender, user } = renderDrawer();
    await choosePrototype(user, /E\.656/);
    await user.click(screen.getByRole('button', { name: 'Save and add another' }));
    await waitFor(() => expect(commands.addRollingStockToModel).toHaveBeenCalledOnce());
    await waitFor(() => expect(save()).toBeEnabled());
    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onClose).toHaveBeenCalledOnce();

    // The next time it starts from an empty form, without changes to lose
    await rerender({ open: false });
    await rerender({ open: true });
    expect(screen.getByLabelText(/^Prototype/)).not.toHaveTextContent('E.656');
    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onClose).toHaveBeenCalledTimes(2);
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
