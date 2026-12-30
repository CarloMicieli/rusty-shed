import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/svelte';
import InPlaceSelectEdit from '#lib/components/InPlaceSelectEdit.svelte';

vi.mock('#lib/paraglide/messages.js', () => ({
  edit_save_error: () => 'Failed to save',
  edit_field_placeholder_empty: () => '—',
  seller_option_favourite: () => 'favourite',
  searchable_select_search_placeholder: () => 'Search',
  searchable_select_search_or_create_placeholder: () => 'Search or type',
  searchable_select_create: ({ name }: { name: string }) => `Add ${name}`,
  app_search_no_results: () => 'No results'
}));

const OPTIONS = [
  { value: 'PLASTIC', label: 'Plastic' },
  { value: 'METAL', label: 'Metal' },
  { value: 'COMPOSITE', label: 'Composite' }
];

const BASE_PROPS = {
  value: 'PLASTIC',
  displayLabel: 'Plastic',
  options: OPTIONS,
  onSave: vi.fn().mockResolvedValue(undefined)
};

describe('InPlaceSelectEdit', () => {
  describe('Closed state', () => {
    it('renders the display label as trigger text', () => {
      const { container } = render(InPlaceSelectEdit, { props: BASE_PROPS });
      expect(container.textContent).toContain('Plastic');
      expect(container.querySelector('[role="listbox"]')).toBeNull();
    });

    it('shows placeholder when value is empty', () => {
      const { container } = render(InPlaceSelectEdit, {
        props: { ...BASE_PROPS, value: '', displayLabel: '', placeholder: 'Select…' }
      });
      expect(container.textContent).toContain('Select…');
    });

    it('does not render a listbox when closed', () => {
      const { container } = render(InPlaceSelectEdit, { props: BASE_PROPS });
      expect(container.querySelector('[role="listbox"]')).toBeNull();
    });
  });

  describe('Open state', () => {
    it('opens the floating panel when trigger is clicked', async () => {
      const { container } = render(InPlaceSelectEdit, { props: BASE_PROPS });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      expect(container.querySelector('[role="listbox"]')).not.toBeNull();
    });

    it('renders all options in the panel', async () => {
      const { container } = render(InPlaceSelectEdit, { props: BASE_PROPS });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      const items = container.querySelectorAll('[role="option"]');
      expect(items).toHaveLength(OPTIONS.length);
    });

    it('calls onSave and closes panel when an option is clicked', async () => {
      const onSave = vi.fn().mockResolvedValue(undefined);
      const { container } = render(InPlaceSelectEdit, { props: { ...BASE_PROPS, onSave } });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);

      const metalOption = Array.from(container.querySelectorAll('[role="option"]')).find((el) =>
        el.textContent?.includes('Metal')
      ) as HTMLElement;
      await fireEvent.click(metalOption);

      expect(onSave).toHaveBeenCalledWith('METAL');
    });

    it('closes the panel without saving when Escape is pressed', async () => {
      const onSave = vi.fn().mockResolvedValue(undefined);
      const { container } = render(InPlaceSelectEdit, { props: { ...BASE_PROPS, onSave } });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      expect(container.querySelector('[role="listbox"]')).not.toBeNull();

      await fireEvent.keyDown(document, { key: 'Escape' });
      expect(container.querySelector('[role="listbox"]')).toBeNull();
      expect(onSave).not.toHaveBeenCalled();
    });

    it('calls onActivate when opened and onDeactivate when closed', async () => {
      const onActivate = vi.fn();
      const onDeactivate = vi.fn();
      const { container } = render(InPlaceSelectEdit, {
        props: {
          ...BASE_PROPS,
          onSave: vi.fn().mockResolvedValue(undefined),
          onActivate,
          onDeactivate
        }
      });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      expect(onActivate).toHaveBeenCalledOnce();

      await fireEvent.keyDown(document, { key: 'Escape' });
      expect(onDeactivate).toHaveBeenCalledOnce();
    });

    it('shows an error message if onSave rejects', async () => {
      const onSave = vi.fn().mockRejectedValue(new Error('save failed'));
      const { container } = render(InPlaceSelectEdit, { props: { ...BASE_PROPS, onSave } });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);

      const metalOption = Array.from(container.querySelectorAll('[role="option"]')).find((el) =>
        el.textContent?.includes('Metal')
      ) as HTMLElement;
      await fireEvent.click(metalOption);

      // Wait for the async onSave to reject and error to render
      await vi.waitFor(() => {
        expect(container.querySelector('[role="alert"]')).not.toBeNull();
      });
      expect(container.querySelector('[role="alert"]')?.textContent).toContain('Failed to save');
    });
  });

  it('says which field it is, its value, and the option reached with the keyboard', async () => {
    const scrolled = vi.fn();
    Element.prototype.scrollIntoView = scrolled;
    render(InPlaceSelectEdit, { props: { ...BASE_PROPS, ariaLabel: 'Material' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Material: Plastic' }));

    const list = screen.getByRole('listbox', { name: 'Material' });
    scrolled.mockClear();
    await fireEvent.keyDown(list, { key: 'ArrowDown' });

    const metal = screen.getByRole('option', { name: 'Metal' });
    expect(list).toHaveAttribute('aria-activedescendant', metal.id);
    expect(scrolled.mock.contexts).toEqual([metal]);
  });

  it('finds an option of a long list by its name', async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    render(InPlaceSelectEdit, { props: { ...BASE_PROPS, isSearchable: true, onSave } });
    await fireEvent.click(screen.getByRole('button'));

    const search = screen.getByRole('combobox', { name: 'Search' });
    expect(search).toHaveFocus();
    await fireEvent.input(search, { target: { value: 'zzz' } });
    expect(screen.getByText('No results')).toBeInTheDocument();
    await fireEvent.input(search, { target: { value: 'met' } });
    expect(screen.getAllByRole('option')).toHaveLength(1);
    await fireEvent.keyDown(search, { key: 'Enter' });

    expect(onSave).toHaveBeenCalledWith('METAL');
  });

  it('moves over the options with the keyboard, skipping the headings', async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    render(InPlaceSelectEdit, {
      props: {
        value: 'a',
        displayLabel: 'A',
        options: [
          { value: 'a', label: 'A', isFavourite: true, group: 'Favourites' },
          { value: 'b', label: 'B', group: 'Others' }
        ],
        onSave
      }
    });
    await fireEvent.click(screen.getByRole('button'));

    expect(screen.getByText('Favourites')).toBeInTheDocument();
    expect(screen.getByText('Others')).toBeInTheDocument();
    expect(screen.getAllByRole('option')).toHaveLength(2);
    expect(screen.getByRole('option', { name: /favourite/ })).toHaveTextContent('A');

    const list = screen.getByRole('listbox');
    await fireEvent.keyDown(list, { key: 'ArrowDown' });
    await fireEvent.keyDown(list, { key: 'Enter' });
    expect(onSave).toHaveBeenCalledWith('b');
  });

  it('adds what was typed when no option has that name, and saves it', async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    const onCreate = vi.fn().mockResolvedValue({ ok: true, value: 'new' });
    render(InPlaceSelectEdit, {
      props: { ...BASE_PROPS, isSearchable: true, onSave, onCreate }
    });
    await fireEvent.click(screen.getByRole('button'));

    await fireEvent.input(screen.getByRole('combobox'), { target: { value: ' zzz ' } });
    await fireEvent.click(screen.getByRole('button', { name: /zzz/ }));

    expect(onCreate).toHaveBeenCalledWith('zzz');
    await vi.waitFor(() => expect(onSave).toHaveBeenCalledWith('new'));
  });
});
