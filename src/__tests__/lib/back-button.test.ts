import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

type Handler = (payload: { canGoBack: boolean }) => void;
const app = vi.hoisted(() => ({ exit: vi.fn(), onBackButtonPress: vi.fn() }));
vi.mock('@tauri-apps/api/app', () => app);

import AddMenu from '#lib/components/navigation/AddMenu.svelte';
import { handleBackButton } from '#lib/back-button.ts';

const unregister = vi.fn(() => Promise.resolve());
const press = (canGoBack: boolean) =>
  (app.onBackButtonPress.mock.lastCall![0] as Handler)({ canGoBack });

describe('handleBackButton', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    app.onBackButtonPress.mockResolvedValue({ unregister });
    vi.spyOn(history, 'back').mockImplementation(() => {});
    vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Mozilla/5.0 (Linux; Android 16; wv)');
  });
  afterEach(cleanup);

  it('closes the open dialog before it leaves the page', async () => {
    const onClose = vi.fn();
    const stop = handleBackButton();
    render(AddMenu, {
      open: true,
      onClose,
      onAddPurchase: vi.fn(),
      onAddWishlistItem: vi.fn(),
      onLogMaintenance: vi.fn()
    });
    await screen.findByRole('dialog', { name: 'Add' });
    press(true);
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(history.back).not.toHaveBeenCalled();

    stop();
    await waitFor(() => expect(unregister).toHaveBeenCalledOnce());
  });

  it('goes to the page before, and leaves the app on the first one', () => {
    handleBackButton();
    press(true);
    expect(history.back).toHaveBeenCalledOnce();
    expect(app.exit).not.toHaveBeenCalled();
    press(false);
    expect(history.back).toHaveBeenCalledOnce();
    expect(app.exit).toHaveBeenCalledOnce();
  });

  it('is only for Android', () => {
    vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Mozilla/5.0 (X11; Linux x86_64)');
    handleBackButton()();
    expect(app.onBackButtonPress).not.toHaveBeenCalled();
  });
});
