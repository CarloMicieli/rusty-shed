import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Plus from '@lucide/svelte/icons/plus';
import PageBarHarness from '../../stubs/PageBarHarness.svelte';

const route = vi.hoisted(() => ({ pathname: '/publications' }));
vi.mock('$app/state', () => ({
  page: {
    get url() {
      return { pathname: route.pathname };
    }
  }
}));

const query = vi.hoisted(() => ({ isWide: false }));
vi.mock('svelte/reactivity', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  MediaQuery: class {
    get current() {
      return query.isWide;
    }
  }
}));

const props = {
  title: 'Publications',
  subtitle: 'Library',
  description: 'Books and magazines',
  action: { label: 'Add publication', icon: Plus, onclick: vi.fn() }
};

describe('PageBar', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    query.isWide = false;
    route.pathname = '/publications';
  });

  it('has the title and the actions of the page in a small window, in place of its header', async () => {
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    render(PageBarHarness, { ...props, hasHeader: true });

    const bar = screen.getByRole('banner');
    expect(await screen.findByRole('heading', { name: 'Publications' })).toBeInTheDocument();
    expect(bar).toContainElement(screen.getByRole('heading'));
    expect(screen.queryByText('Library')).not.toBeInTheDocument();
    expect(screen.queryByText('Books and magazines')).not.toBeInTheDocument();

    const add = screen.getByRole('button', { name: 'Add publication' });
    expect(bar).toContainElement(add);
    await user.click(add);
    expect(props.action.onclick).toHaveBeenCalledOnce();
  });

  it('follows the title of the page', async () => {
    const { rerender } = render(PageBarHarness, { ...props, hasHeader: true });
    await rerender({ title: 'Books' });
    expect(screen.getByRole('heading')).toHaveTextContent('Books');
  });

  it('has the name of the app on the home page, in place of its title', () => {
    route.pathname = '/dashboard';
    render(PageBarHarness, { ...props, title: 'Home', hasHeader: true });

    const bar = screen.getByRole('banner');
    expect(bar).toContainElement(screen.getByRole('heading', { name: 'Rusty Shed' }));
    expect(screen.queryByText('Home')).not.toBeInTheDocument();
    expect(bar).toContainElement(screen.getByRole('button', { name: 'Add publication' }));
  });

  it('leaves everything to the header of the page in a large window', () => {
    query.isWide = true;
    render(PageBarHarness, { ...props, hasHeader: true });

    expect(screen.getByRole('banner').childElementCount).toBe(0);
    expect(screen.getByRole('main')).toContainElement(screen.getByRole('heading'));
    expect(screen.getByText('Library')).toBeInTheDocument();
    expect(screen.getByRole('main')).toContainElement(
      screen.getByRole('button', { name: 'Add publication' })
    );
  });

  it.each([
    ['/collection/item-1', 'Collection'],
    ['/search', 'Rusty Shed']
  ])('names the section, or the app, for %s with a heading of its own', (pathname, name) => {
    route.pathname = pathname;
    // The header of the page before is gone
    render(PageBarHarness, { ...props, hasHeader: true }).unmount();
    render(PageBarHarness, { ...props, hasHeader: false });

    expect(screen.getByRole('banner')).toHaveTextContent(name);
    expect(screen.queryByRole('heading')).not.toBeInTheDocument();
  });
});
