import { describe, expect, it } from 'vitest';
import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';

describe('createDrawerForm', () => {
  it('hides validation errors until touch() is called', () => {
    const form = createDrawerForm({
      initial: () => ({ name: '' }),
      validate: (values) => ({ name: values.name ? '' : 'Required' })
    });

    expect(form.errors).toEqual({});
    expect(form.isValid).toBe(false);

    form.touch();
    expect(form.errors).toEqual({ name: 'Required' });
  });

  it('tracks dirty state and reset lifecycle', () => {
    const form = createDrawerForm({
      initial: () => ({ quantity: 1 })
    });

    expect(form.isDirty).toBe(false);
    form.values.quantity = 2;
    expect(form.isDirty).toBe(true);

    form.reset();
    expect(form.values.quantity).toBe(1);
    expect(form.isDirty).toBe(false);
    expect(form.touched).toBe(false);
  });

  it('syncInitial() updates baseline for dirty checks', () => {
    const form = createDrawerForm({
      initial: () => ({ category: 'A' })
    });

    form.values.category = 'B';
    expect(form.isDirty).toBe(true);

    form.syncInitial();
    expect(form.isDirty).toBe(false);
  });

  it('reset(next) applies external state snapshot', () => {
    const form = createDrawerForm({
      initial: () => ({ amount: 100, note: '' })
    });

    form.touch();
    form.reset({ amount: 250, note: 'Updated' });

    expect(form.values).toEqual({ amount: 250, note: 'Updated' });
    expect(form.touched).toBe(false);
    expect(form.isDirty).toBe(false);
  });

  it('starts clean when every initial state is different', () => {
    const form = createDrawerForm({
      initial: () => ({ items: [{ uid: crypto.randomUUID(), name: '' }] })
    });
    expect(form.isDirty).toBe(false);

    form.values.items[0].name = 'Diesel';
    expect(form.isDirty).toBe(true);
    form.values.items[0].name = '';
    expect(form.isDirty).toBe(false);

    form.values.items.push({ uid: crypto.randomUUID(), name: '' });
    expect(form.isDirty).toBe(true);
    form.reset();
    expect(form.isDirty).toBe(false);
    expect(form.values.items).toHaveLength(1);
  });

  it('treats a cleared field as empty, whether it holds null or an empty text', () => {
    const form = createDrawerForm<{ count: number | string | null; text: string | null }>({
      initial: () => ({ count: '', text: null })
    });
    form.values.count = 0;
    expect(form.isDirty).toBe(true);
    form.values.count = null;
    form.values.text = '';
    expect(form.isDirty).toBe(false);
  });

  it('counts a number that cannot be read as a change', () => {
    const form = createDrawerForm<{ price: number | null }>({ initial: () => ({ price: null }) });
    form.values.price = NaN;
    expect(form.isDirty).toBe(true);
  });
});
