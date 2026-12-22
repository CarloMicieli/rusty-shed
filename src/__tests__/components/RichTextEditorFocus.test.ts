import { describe, it, expect, vi, beforeEach } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import type { Editor } from '@tiptap/core';
import RichTextEditor from '$lib/components/RichTextEditor.svelte';

// Uses the real Tiptap editor: focusing and blurring dispatch transactions a mock would hide.

async function openEditor(value: string | null, onSave: (value: string) => Promise<void>) {
  const { container } = render(RichTextEditor, { props: { value, editable: true, onSave } });
  await fireEvent.click(container.firstElementChild as HTMLElement);

  return waitFor(() => {
    const element = container.querySelector<HTMLElement & { editor: Editor }>('.tiptap');
    expect(element).not.toBeNull();
    expect(document.activeElement).toBe(element);
    return element!;
  });
}

describe('RichTextEditor - Focus', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  it('takes the focus when it opens, with the cursor at the end of the text', async () => {
    const element = await openEditor('Some text', vi.fn().mockResolvedValue(undefined));

    const { selection, doc } = element.editor.state;
    expect(selection.empty).toBe(true);
    expect(selection.to).toBe(doc.content.size - 1);
  });

  it.each([
    ['no text', null],
    ['a paragraph', 'Some text'],
    ['a list', '- one\n- two'],
    ['a heading', '# Title']
  ])('closes without saving when nothing was changed in %s', async (_, value) => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    const element = await openEditor(value, onSave);

    element.blur();

    await waitFor(() => expect(document.querySelector('.tiptap')).toBeNull());
    expect(onSave).not.toHaveBeenCalled();
  });

  it('saves on blur what was typed at the cursor', async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    const element = await openEditor('Some text', onSave);

    const { view } = element.editor;
    view.dispatch(view.state.tr.insertText(' more'));
    element.blur();

    await waitFor(() => expect(onSave).toHaveBeenCalledWith('Some text more'));
    await waitFor(() => expect(document.querySelector('.tiptap')).toBeNull());
  });
});
