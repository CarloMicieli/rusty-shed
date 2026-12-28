import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import DrawerInput from '#lib/components/drawer/DrawerInput.svelte';
import LocalizedFields from '#lib/components/LocalizedFields.svelte';
import { Input } from '#lib/components/ui/input/index.ts';
import { Textarea } from '#lib/components/ui/textarea/index.ts';

const INVALID_BORDER = 'aria-invalid:border-destructive';

describe('invalid text fields', () => {
  const props = { 'aria-invalid': 'true', 'aria-describedby': 'message', class: 'border' } as const;

  it.each([
    ['Input', () => render(Input, props)],
    ['Textarea', () => render(Textarea, props)],
    ['DrawerInput', () => render(DrawerInput, props)]
  ])('gives %s the same red border as the lists', (_, renderField) => {
    renderField();

    const field = screen.getByRole('textbox');
    expect(field.getAttribute('aria-invalid')).toBe('true');
    expect(field.getAttribute('aria-describedby')).toBe('message');
    expect(field.classList).toContain(INVALID_BORDER);
  });

  it('marks the long texts of every language as invalid', () => {
    render(LocalizedFields, {
      id: 'description',
      label: 'Description',
      value: { en: '', it: '', de: '', fr: '' },
      multiline: true,
      error: 'Required'
    });

    for (const field of screen.getAllByRole('textbox')) {
      expect(field.getAttribute('aria-invalid')).toBe('true');
    }
  });
});
