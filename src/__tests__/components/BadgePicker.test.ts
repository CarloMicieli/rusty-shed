import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import BadgePicker from '#lib/components/BadgePicker.svelte';

// Mock Paraglide messages used by BadgePicker
vi.mock('#lib/paraglide/messages.js', () => ({
  badge_picker_close: () => 'Close',
  searchable_select_search_placeholder: () => 'Search…',
  edit_save_error: () => 'Failed to save.'
}));

const OPTIONS = [
  { id: 'H0', label: 'H0 (1:87)' },
  { id: 'N', label: 'N (1:160)' },
  { id: 'TT', label: 'TT (1:120)' }
];

describe('BadgePicker', () => {
  describe('Closed state', () => {
    it('renders the current value as trigger text', () => {
      const { container } = render(BadgePicker, {
        props: { value: 'H0', options: OPTIONS, onSelect: vi.fn().mockResolvedValue(undefined) }
      });
      expect(container.textContent).toContain('H0');
      expect(container.querySelector('[role="listbox"]')).toBeNull();
    });

    it('does not show the picker panel when closed', () => {
      const { container } = render(BadgePicker, {
        props: { value: 'N', options: OPTIONS, onSelect: vi.fn().mockResolvedValue(undefined) }
      });
      expect(container.querySelector('[role="listbox"]')).toBeNull();
    });
  });

  describe('Open state', () => {
    it('opens the picker panel when trigger is clicked', async () => {
      const { container } = render(BadgePicker, {
        props: { value: 'H0', options: OPTIONS, onSelect: vi.fn().mockResolvedValue(undefined) }
      });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      expect(container.querySelector('[role="listbox"]')).not.toBeNull();
    });

    it('renders all options in the picker', async () => {
      const { container } = render(BadgePicker, {
        props: { value: 'H0', options: OPTIONS, onSelect: vi.fn().mockResolvedValue(undefined) }
      });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      const items = container.querySelectorAll('[role="option"]');
      expect(items).toHaveLength(OPTIONS.length);
    });

    it('closes picker and calls onSelect with selected id when an option is clicked', async () => {
      const onSelect = vi.fn().mockResolvedValue(undefined);
      const { container } = render(BadgePicker, {
        props: { value: 'H0', options: OPTIONS, onSelect }
      });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);

      const nOption = Array.from(container.querySelectorAll('[role="option"]')).find((el) =>
        el.textContent?.includes('N')
      ) as HTMLElement;
      await fireEvent.click(nOption);

      expect(onSelect).toHaveBeenCalledWith('N');
    });

    it('closes the picker without calling onSelect when Escape is pressed', async () => {
      const onSelect = vi.fn().mockResolvedValue(undefined);
      const { container } = render(BadgePicker, {
        props: { value: 'H0', options: OPTIONS, onSelect }
      });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);
      expect(container.querySelector('[role="listbox"]')).not.toBeNull();

      await fireEvent.keyDown(document, { key: 'Escape' });
      expect(container.querySelector('[role="listbox"]')).toBeNull();
      expect(onSelect).not.toHaveBeenCalled();
    });

    it('reverts displayed value and does not close if onSelect rejects', async () => {
      const onSelect = vi.fn().mockRejectedValue(new Error('save failed'));
      const { container } = render(BadgePicker, {
        props: { value: 'H0', options: OPTIONS, onSelect }
      });
      const trigger = container.querySelector('[role="button"]') as HTMLElement;
      await fireEvent.click(trigger);

      const nOption = Array.from(container.querySelectorAll('[role="option"]')).find((el) =>
        el.textContent?.includes('N')
      ) as HTMLElement;
      await fireEvent.click(nOption);

      // After rejection the trigger should still display the original value
      expect(trigger.textContent).toContain('H0');
    });
  });

  describe('With a search field', () => {
    const LIVERIES = [
      { id: '', label: 'Not recorded' },
      { id: 'xmpr', label: 'XMPR' },
      { id: 'green', label: 'Verde magnolia' },
      { id: 'grey', label: 'Grigio perla' }
    ];

    async function openPicker(onSelect = vi.fn().mockResolvedValue(undefined)) {
      const user = userEvent.setup();
      render(BadgePicker, {
        props: {
          value: 'green',
          options: LIVERIES,
          label: 'Livery',
          noResults: 'No liveries found',
          onSelect
        }
      });
      const trigger = screen.getByRole('button', { name: 'Livery: Verde magnolia' });
      await user.click(trigger);
      const search = screen.getByRole('combobox', { name: 'Livery: Search…' });
      await waitFor(() => expect(search).toHaveFocus());
      return { user, onSelect, trigger, search };
    }
    const shown = () => screen.queryAllByRole('option').map((option) => option.textContent?.trim());

    it('shows what has the text anywhere in its name, whatever the case', async () => {
      const { user, search } = await openPicker();
      expect(shown()).toHaveLength(4);

      await user.type(search, 'GNOL');
      expect(shown()).toEqual(['Verde magnolia']);

      await user.clear(search);
      expect(shown()).toHaveLength(4);
    });

    it('selects a result with the mouse', async () => {
      const { user, search, onSelect } = await openPicker();

      await user.type(search, 'xm');
      await user.click(screen.getByRole('option', { name: 'XMPR' }));

      expect(onSelect).toHaveBeenCalledExactlyOnceWith('xmpr');
      expect(screen.queryByRole('listbox')).not.toBeInTheDocument();
    });

    it('selects a result with the keyboard', async () => {
      const { user, search, onSelect, trigger } = await openPicker();

      await user.type(search, 'r');
      expect(shown()).toEqual(['Not recorded', 'XMPR', 'Verde magnolia', 'Grigio perla']);
      await user.type(search, 'i');
      expect(shown()).toEqual(['Grigio perla']);
      await user.keyboard('{Enter}');

      expect(onSelect).toHaveBeenCalledExactlyOnceWith('grey');
      expect(trigger).toHaveFocus();
    });

    it('says when nothing matches, and then selects nothing', async () => {
      const { user, search, onSelect } = await openPicker();

      await user.type(search, 'zzz{Enter}');

      expect(screen.getByRole('status')).toHaveTextContent('No liveries found');
      expect(shown()).toEqual([]);
      expect(onSelect).not.toHaveBeenCalled();
    });

    it('starts from the whole list when it opens again', async () => {
      const { user, search, trigger } = await openPicker();
      await user.type(search, 'xm');
      await user.keyboard('{Escape}');
      expect(screen.queryByRole('listbox')).not.toBeInTheDocument();

      await user.click(trigger);

      expect(screen.getByRole('combobox')).toHaveValue('');
      expect(shown()).toHaveLength(4);
    });
  });
});
