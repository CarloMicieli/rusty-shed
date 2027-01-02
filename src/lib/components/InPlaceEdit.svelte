<script lang="ts">
  /**
   * InPlaceEdit Component
   *
   * A click-to-edit primitive that allows inline editing of text fields.
   * Supports four visual states: idle, hover affordance, active edit, and
   * a floating Save/Cancel pill.
   *
   * @component
   * @example
   * ```svelte
   * <InPlaceEdit
   *   value={model.description}
   *   multiline={true}
   *   onSave={async (v) => { await commands.updateRailwayModelText({...}); }}
   * />
   * ```
   */
  import { tick } from 'svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { InvalidInputError } from '#lib/utils/user-input.ts';

  interface InPlaceEditProps {
    /** Current value displayed and edited. */
    value: string;
    /** Override the text shown in view mode (e.g. a formatted date, or a calculated value that
     * is not a draft for this one). Falls back to value. */
    displayValue?: string;
    /** Placeholder shown when value is empty. */
    placeholder?: string;
    /** Whether to render a <textarea> instead of an <input>. */
    multiline?: boolean;
    /** Input type — 'text' (default) or 'date'. */
    type?: 'text' | 'date';
    /** What the value is, for screen readers. */
    label?: string;
    /** Id of an element that explains the value. */
    describedby?: string;
    /** Shown below the field while editing, such as the accepted formats. */
    hint?: string;
    /** As wide as its content, to sit in a line with others. */
    inline?: boolean;
    /** The keyboard to offer on phones. */
    inputmode?: 'text' | 'numeric';
    /** Classes of the value and of its field, such as a larger target. */
    class?: string;
    /** Leave without saving when nothing changed. */
    skipUnchanged?: boolean;
    /** Called when the user commits the new value (blur or Save click). */
    onSave: (value: string) => Promise<void>;
    /** Called when the user activates edit mode (for cross-card coordination). */
    onActivate?: () => void;
    /** Called when the user exits edit mode (for cross-card coordination). */
    onDeactivate?: () => void;
  }

  let {
    value,
    displayValue,
    placeholder,
    multiline = false,
    type = 'text',
    label,
    describedby,
    hint,
    inline = false,
    skipUnchanged = false,
    inputmode,
    class: className,
    onSave,
    onActivate,
    onDeactivate
  }: InPlaceEditProps = $props();

  let isEditing = $state(false);
  // Initialized to empty; always assigned from `value` prop inside startEditing()
  let editValue = $state('');
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  const hintId = $props.id();
  let buttonEl = $state<HTMLButtonElement | null>(null);
  let inputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  $effect(() => {
    if (isEditing && inputEl) {
      inputEl.focus();
    }
  });

  const shownPlaceholder = $derived(placeholder ?? m.edit_field_placeholder_empty());

  function startEditing() {
    editValue = value;
    error = null;
    isEditing = true;
    onActivate?.();
  }

  function cancel() {
    editValue = value;
    error = null;
    isEditing = false;
    onDeactivate?.();
  }

  /** Back to where the keyboard was, which editing took away */
  async function focusButton() {
    await tick();
    buttonEl?.focus();
  }

  async function save() {
    if (isSaving || !isEditing) return;
    if (skipUnchanged && editValue === value) {
      cancel();
      return;
    }
    isSaving = true;
    error = null;
    try {
      await onSave(editValue);
      isEditing = false;
      onDeactivate?.();
    } catch (err) {
      error = err instanceof InvalidInputError ? err.message : m.edit_save_error();
    } finally {
      isSaving = false;
    }
  }

  async function handleBlur() {
    await save();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      cancel();
      void focusButton();
    } else if (!multiline && e.key === 'Enter') {
      e.preventDefault();
      void save().then(() => (isEditing ? undefined : focusButton()));
    }
  }
</script>

{#if isEditing}
  <div class={['relative', inline && 'w-36 max-w-full']}>
    {#if multiline}
      <textarea
        bind:this={inputEl}
        aria-label={label}
        aria-describedby={hint ? hintId : undefined}
        aria-invalid={error ? true : undefined}
        class="w-full resize-none rounded border border-primary bg-card p-1 text-sm text-foreground ring-1 ring-primary/30 outline-none"
        bind:value={editValue}
        onblur={handleBlur}
        onkeydown={handleKeydown}
        disabled={isSaving}
        rows={3}></textarea>
    {:else}
      <input
        bind:this={inputEl}
        aria-label={label}
        aria-describedby={hint ? hintId : undefined}
        aria-invalid={error ? true : undefined}
        {type}
        {inputmode}
        class={[
          'w-full rounded border border-primary bg-card p-1 text-sm text-foreground ring-1 ring-primary/30 outline-none',
          className
        ]}
        bind:value={editValue}
        onblur={handleBlur}
        onkeydown={handleKeydown}
        disabled={isSaving}
      />
    {/if}

    {#if isSaving}
      <span
        class="absolute top-1/2 right-1.5 inline-block h-3 w-3 -translate-y-1/2 animate-spin rounded-full border-2 border-primary border-t-transparent"
      ></span>
    {/if}
    {#if hint}
      <p id={hintId} class="mt-1 text-xs text-muted-foreground">{hint}</p>
    {/if}
    {#if error}
      <p class="mt-1 text-xs text-red-400" role="alert">{error}</p>
    {/if}
  </div>
{:else}
  <button
    bind:this={buttonEl}
    type="button"
    aria-label={label && `${label}: ${displayValue || value || shownPlaceholder}`}
    aria-describedby={describedby}
    class={[
      'group relative -mx-1 cursor-pointer rounded bg-transparent p-1 text-left outline-1 outline-transparent transition-colors duration-150 outline-dashed hover:bg-primary/15 hover:outline-primary/40 focus-visible:ring-2 focus-visible:ring-ring',
      !inline && 'w-full',
      className
    ]}
    onclick={startEditing}
  >
    {#if value || displayValue}
      <span class={['text-sm text-foreground', multiline && 'break-words whitespace-pre-line']}>
        {displayValue ?? value}
      </span>
    {:else}
      <span class="text-sm text-muted-foreground italic">{shownPlaceholder}</span>
    {/if}
  </button>
{/if}
