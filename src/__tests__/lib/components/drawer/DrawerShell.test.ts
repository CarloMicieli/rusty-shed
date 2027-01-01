import type { BeforeNavigate } from '$app/navigation';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor, cleanup, fireEvent } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));

vi.mock('#lib/paraglide/messages.js', () => ({
  drawer_discard_title: () => 'Discard changes?',
  drawer_discard_description: () => 'You have unsaved changes. Discard them?',
  drawer_discard_confirm: () => 'Discard',
  drawer_discard_cancel: () => 'Keep editing'
}));

// Import wrapper AFTER mocks
import DrawerShellWrapper from './DrawerShellWrapper.svelte';
import { holdNavigation } from '#lib/navigation-guard.ts';

describe('DrawerShell', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  // ── Visibility ──────────────────────────────────────────────────────────────

  it('renders nothing when open=false', () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: false, onClose } });

    expect(screen.queryByText('Test Drawer')).toBeNull();
    expect(screen.queryByText('Drawer body content')).toBeNull();
  });

  it('renders overlay, panel, header and body when open=true', async () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose } });

    await waitFor(() => {
      expect(screen.getByText('Test Drawer')).toBeInTheDocument();
      expect(screen.getByText('Drawer body content')).toBeInTheDocument();
      expect(screen.getByText('Footer')).toBeInTheDocument();
    });
  });

  // ── Size classes ────────────────────────────────────────────────────────────

  it.each([
    ['md', 'max-w-lg'],
    ['lg', 'max-w-2xl'],
    ['xl', 'max-w-3xl']
  ] as const)('applies correct size class for size="%s"', async (size, expectedClass) => {
    const onClose = vi.fn();
    const { container } = render(DrawerShellWrapper, { props: { open: true, onClose, size } });

    await waitFor(() => {
      expect(screen.getByRole('dialog')).toBeInTheDocument();
    });

    const panel = container.querySelector('[role="dialog"]');
    expect(panel?.className).toContain(expectedClass);
  });

  // ── Overlay click (no changes) ───────────────────────────────────────────────

  it('calls onClose when overlay clicked and no changes', async () => {
    const onClose = vi.fn();
    const { container } = render(DrawerShellWrapper, {
      props: { open: true, onClose, hasChanges: false }
    });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    const overlay = container.querySelector('[role="presentation"]') as HTMLElement;
    fireEvent.click(overlay);

    expect(onClose).toHaveBeenCalledOnce();
  });

  // ── Overlay click (with changes) ─────────────────────────────────────────────

  it('shows discard dialog when overlay clicked with hasChanges=true', async () => {
    const onClose = vi.fn();
    const { container } = render(DrawerShellWrapper, {
      props: { open: true, onClose, hasChanges: true }
    });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    const overlay = container.querySelector('[role="presentation"]') as HTMLElement;
    fireEvent.click(overlay);

    await waitFor(() => {
      expect(screen.getByText('Discard changes?')).toBeInTheDocument();
    });
    expect(onClose).not.toHaveBeenCalled();
  });

  // ── Discard dialog actions ───────────────────────────────────────────────────

  it('calls onClose when discard confirm clicked', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    const { container } = render(DrawerShellWrapper, {
      props: { open: true, onClose, hasChanges: true }
    });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    const overlay = container.querySelector('[role="presentation"]') as HTMLElement;
    fireEvent.click(overlay);

    await waitFor(() => expect(screen.getByText('Discard changes?')).toBeInTheDocument());

    await user.click(screen.getByRole('button', { name: 'Discard' }));
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('dismisses discard dialog when cancel clicked without calling onClose', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    const { container } = render(DrawerShellWrapper, {
      props: { open: true, onClose, hasChanges: true }
    });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    const overlay = container.querySelector('[role="presentation"]') as HTMLElement;
    fireEvent.click(overlay);

    await waitFor(() => expect(screen.getByText('Discard changes?')).toBeInTheDocument());

    await user.click(screen.getByRole('button', { name: 'Keep editing' }));

    await waitFor(() => {
      expect(screen.queryByText('Discard changes?')).toBeNull();
    });
    expect(onClose).not.toHaveBeenCalled();
  });

  // ── Custom discard strings ───────────────────────────────────────────────────

  it('uses custom discardTitle and discardConfirm props', async () => {
    const onClose = vi.fn();
    const { container } = render(DrawerShellWrapper, {
      props: {
        open: true,
        onClose,
        hasChanges: true,
        discardTitle: 'Discard wishlist item?',
        discardConfirm: 'Yes, discard'
      }
    });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    const overlay = container.querySelector('[role="presentation"]') as HTMLElement;
    fireEvent.click(overlay);

    await waitFor(() => {
      expect(screen.getByText('Discard wishlist item?')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Yes, discard' })).toBeInTheDocument();
    });
  });

  // ── Focus management ────────────────────────────────────────────────────

  it('moves initial focus into the drawer and traps Tab at the boundaries', async () => {
    const user = userEvent.setup();
    render(DrawerShellWrapper, { props: { open: true, onClose: vi.fn(), hasChanges: false } });

    const closeButton = await screen.findByLabelText('close drawer');
    await waitFor(() => expect(closeButton).toHaveFocus());

    await user.keyboard('{Tab}');
    expect(screen.getByRole('button', { name: 'Body action' })).toHaveFocus();

    await user.keyboard('{Tab}');
    expect(closeButton).toHaveFocus();
  });

  it.each([
    ['field', 'First field'],
    ['picker', 'Picker'],
    ['options', 'Monthly']
  ] as const)('starts from the first %s of the body', async (content, label) => {
    render(DrawerShellWrapper, { props: { open: true, onClose: vi.fn(), content } });
    await waitFor(() => expect(screen.getByLabelText(label)).toHaveFocus());
  });

  it('goes to the first field once it is loaded', async () => {
    const props = { open: true, onClose: vi.fn() };
    const { rerender } = render(DrawerShellWrapper, { props });
    await waitFor(() => expect(screen.getByLabelText('close drawer')).toHaveFocus());

    await rerender({ ...props, content: 'field' });
    await waitFor(() => expect(screen.getByLabelText('First field')).toHaveFocus());
  });

  it('leaves the focus where the user moved it while the fields were loading', async () => {
    const props = { open: true, onClose: vi.fn() };
    const { rerender } = render(DrawerShellWrapper, { props });
    await waitFor(() => expect(screen.getByLabelText('close drawer')).toHaveFocus());
    const action = screen.getByRole('button', { name: 'Body action' });
    action.focus();

    await rerender({ ...props, content: 'field' });
    await new Promise((resolve) => setTimeout(resolve));
    expect(action).toHaveFocus();
  });

  it('does not open the keyboard of a phone', async () => {
    const userAgent = vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Android');
    render(DrawerShellWrapper, { props: { open: true, onClose: vi.fn(), content: 'field' } });
    await waitFor(() => expect(screen.getByRole('dialog')).toHaveFocus());
    userAgent.mockRestore();
  });

  it('restores focus to the opening control when the drawer closes', async () => {
    const opener = document.createElement('button');
    opener.textContent = 'Open drawer';
    document.body.append(opener);
    opener.focus();

    const { rerender } = render(DrawerShellWrapper, {
      props: { open: true, onClose: vi.fn(), hasChanges: false }
    });

    await waitFor(() => expect(screen.getByLabelText('close drawer')).toHaveFocus());
    await rerender({ open: false, onClose: vi.fn(), hasChanges: false });

    await waitFor(() => expect(opener).toHaveFocus());
    opener.remove();
  });

  it('restores focus when the drawer is removed while open', async () => {
    const opener = document.createElement('button');
    document.body.append(opener);
    opener.focus();

    const { unmount } = render(DrawerShellWrapper, { props: { open: true, onClose: vi.fn() } });
    await waitFor(() => expect(screen.getByLabelText('close drawer')).toHaveFocus());
    unmount();

    expect(opener).toHaveFocus();
    opener.remove();
  });

  // ── Escape key ───────────────────────────────────────────────────────────────

  it('calls onClose on Escape when no changes', async () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: false } });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('shows discard dialog on Escape when hasChanges=true', async () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: true } });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    fireEvent.keyDown(window, { key: 'Escape' });

    await waitFor(() => {
      expect(screen.getByText('Discard changes?')).toBeInTheDocument();
    });
    expect(onClose).not.toHaveBeenCalled();
  });

  // ── Leaving the page ─────────────────────────────────────────────────────────

  const target = new URL('http://localhost/wishlists');

  function leavePage() {
    return holdNavigation({
      type: 'link',
      to: { url: target },
      willUnload: false,
      cancel: vi.fn()
    } as unknown as BeforeNavigate);
  }

  it('lets the page go when there are no changes', () => {
    render(DrawerShellWrapper, { props: { open: true, onClose: vi.fn() } });

    expect(leavePage()).toBe(false);
    expect(screen.queryByRole('alertdialog')).toBeNull();
  });

  it('asks before the page goes away with changes, and stays when told to', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: true } });

    expect(leavePage()).toBe(true);
    await user.click(await screen.findByRole('button', { name: 'Keep editing' }));

    await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
    expect(onClose).not.toHaveBeenCalled();
    expect(goto).not.toHaveBeenCalled();
  });

  it('closes and goes on to the requested page when the changes are discarded', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: true } });

    expect(leavePage()).toBe(true);
    await user.click(await screen.findByRole('button', { name: 'Discard' }));

    expect(onClose).toHaveBeenCalledOnce();
    await waitFor(() => expect(goto).toHaveBeenCalledExactlyOnceWith(target));
  });

  it('forgets the requested page after editing went on', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: true } });

    leavePage();
    await user.click(await screen.findByRole('button', { name: 'Keep editing' }));
    await user.click(screen.getByLabelText('close drawer'));
    await user.click(await screen.findByRole('button', { name: 'Discard' }));

    expect(onClose).toHaveBeenCalledOnce();
    expect(goto).not.toHaveBeenCalled();
  });

  // ── requestClose via header snippet ─────────────────────────────────────────

  it('header requestClose respects hasChanges guard', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: true } });

    await waitFor(() => expect(screen.getByLabelText('close drawer')).toBeInTheDocument());

    await user.click(screen.getByLabelText('close drawer'));

    await waitFor(() => {
      expect(screen.getByText('Discard changes?')).toBeInTheDocument();
    });
    expect(onClose).not.toHaveBeenCalled();
  });

  it('header requestClose calls onClose directly when no changes', async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, hasChanges: false } });

    await waitFor(() => expect(screen.getByLabelText('close drawer')).toBeInTheDocument());

    await user.click(screen.getByLabelText('close drawer'));

    expect(onClose).toHaveBeenCalledOnce();
  });

  // ── Error prop ───────────────────────────────────────────────────────────────

  it('renders error message when error prop is set', async () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, {
      props: { open: true, onClose, error: 'Something went wrong' }
    });

    await waitFor(() => {
      expect(screen.getByText('Something went wrong')).toBeInTheDocument();
    });
  });

  it('announces the error, outside the scrolling body and above the footer', () => {
    render(DrawerShellWrapper, {
      props: { open: true, onClose: vi.fn(), error: 'Something went wrong' }
    });

    const alert = screen.getByRole('alert');
    // Around the body and the band, which scroll together in small windows
    const body = screen
      .getByText('Drawer body content')
      .closest<HTMLElement>('.max-sm\\:overflow-y-auto');
    expect(alert).toHaveTextContent('Something went wrong');
    expect(body).not.toBeNull();
    expect(body).not.toContainElement(alert);
    expect(alert.previousElementSibling).toBe(body);
    expect(alert.nextElementSibling).toContainElement(screen.getByText('Footer'));
  });

  it('does not render error area when error is null', async () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose, error: null } });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it('leaves room for the keyboard of a phone', async () => {
    const listeners: Record<string, EventListener> = {};
    Object.defineProperty(window, 'visualViewport', {
      configurable: true,
      value: {
        height: 600,
        offsetTop: 0,
        addEventListener: (name: string, cb: EventListener) => {
          listeners[name] = cb;
        },
        removeEventListener: vi.fn()
      }
    });

    Object.defineProperty(window, 'innerHeight', {
      configurable: true,
      value: 900
    });

    render(DrawerShellWrapper, { props: { open: true, onClose: vi.fn() } });

    listeners.resize?.(new Event('resize'));
    const dialog = screen.getByRole('dialog');
    await waitFor(() => expect(dialog).toHaveStyle({ paddingBottom: '300px' }));
    Reflect.deleteProperty(window, 'visualViewport');
  });

  // ── Scroll lock ──────────────────────────────────────────────────────────────

  it('sets body overflow hidden when open', async () => {
    const onClose = vi.fn();
    render(DrawerShellWrapper, { props: { open: true, onClose } });

    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());
    expect(document.body.style.overflow).toBe('hidden');
  });
});
