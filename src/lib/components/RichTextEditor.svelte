<script lang="ts">
  import { untrack, onDestroy, type Snippet } from 'svelte';
  import { Editor } from '@tiptap/core';
  import StarterKit from '@tiptap/starter-kit';
  import { Markdown } from '@tiptap/markdown';
  import { renderMarkdown } from '#lib/utils/markdown.ts';
  import RichTextToolbar from './RichTextToolbar.svelte';

  interface Props {
    value: string | null;
    /** The text to edit, when it is not the one shown */
    draft?: string;
    editable?: boolean;
    placeholder?: string;
    class?: string;
    toolbar?: Snippet<[Editor | null]>;
    footer?: Snippet;
    onSave: (value: string) => Promise<void>;
    onEditingChange?: (isEditing: boolean) => void;
  }

  let {
    value,
    draft,
    editable = false,
    placeholder = 'Click to add details...',
    class: className = '',
    toolbar,
    footer,
    onSave,
    onEditingChange
  }: Props = $props();

  let isEditing = $state(false);
  let isSaving = $state(false);
  // Capture initial value without creating a reactive dependency on the prop
  let localValue = $state(untrack(() => value ?? ''));
  let editorElement = $state<HTMLDivElement | undefined>(undefined);
  let editor = $state<Editor | null>(null);
  // As the editor writes it, which may differ from the text it was given
  let initialMarkdown = '';
  let isDirty = false;

  // Notify parent when editing state changes
  $effect(() => {
    onEditingChange?.(isEditing);
  });

  // Sync when external prop changes (model reload) — but not on isEditing transitions
  $effect(() => {
    const newValue = value ?? ''; // tracked: effect reruns when `value` prop changes
    if (untrack(() => !isEditing)) {
      localValue = newValue;
    }
  });

  const displayHtml = $derived(localValue ? renderMarkdown(localValue) : '');

  function startEditing() {
    if (!editable || isEditing) return;
    isEditing = true;
  }

  async function handleBlur() {
    if (!isEditing || isSaving) return;
    if (!editor || !isDirty || editor.getMarkdown() === initialMarkdown) {
      isEditing = false;
      return;
    }
    await save();
  }

  async function save() {
    if (!editor) return;
    isSaving = true;
    const markdown = editor.getMarkdown();
    const shown = value;
    try {
      await onSave(markdown);
      // A text that is cleared may give way to the one in another language
      localValue = value === shown ? markdown : (value ?? '');
      isEditing = false;
    } catch {
      // Keep editor open on error — onSave should surface the error toast
    } finally {
      isSaving = false;
    }
  }

  $effect(() => {
    if (isEditing && editorElement && !editor) {
      const instance = new Editor({
        element: editorElement,
        extensions: [StarterKit, Markdown],
        content: draft ?? localValue,
        contentType: 'markdown',
        autofocus: 'end',
        editorProps: {
          attributes: {
            class: 'prose prose-invert max-w-none focus:outline-none min-h-[200px] h-full flex-1'
          }
        },
        onTransaction: ({ transaction }) => {
          editor = instance;
          // Focus, blur and selection also dispatch transactions: only user edits count.
          // Changes appended by plugins (e.g. the trailing paragraph) are not in `transaction`.
          if (transaction.docChanged) isDirty = true;
        },
        onBlur: () => {
          handleBlur();
        }
      });
      initialMarkdown = instance.getMarkdown();
      isDirty = false;
      editor = instance;
    }

    if (!isEditing && editor) {
      editor.destroy();
      editor = null;
    }
  });

  onDestroy(() => {
    editor?.destroy();
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="relative flex flex-col rounded-md transition-colors {className} {editable && !isEditing
    ? 'ring-border/40 hover:bg-white/5 hover:ring-1'
    : ''}"
  onclick={startEditing}
>
  {#if isEditing}
    <div class="flex h-full flex-1 flex-col rounded-md ring-1 ring-primary/40">
      {#if toolbar}
        {@render toolbar(editor)}
      {:else}
        <RichTextToolbar {editor} />
      {/if}

      <div class="flex flex-1 overflow-auto p-3">
        <div bind:this={editorElement} class="h-full flex-1"></div>
      </div>

      {#if footer}
        {@render footer()}
      {/if}
    </div>
  {:else if localValue}
    <div class="prose max-w-none px-1 py-0.5 text-sm prose-invert">
      <!-- eslint-disable-next-line svelte/no-at-html-tags -- renderMarkdown lets no HTML through -->
      {@html displayHtml}
    </div>
  {:else}
    <p class="px-1 py-0.5 text-sm text-muted-foreground italic">
      {placeholder}
    </p>
  {/if}
</div>

<style>
  :global(.tiptap) {
    height: 100%;
    min-height: inherit;
  }
</style>
