<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import X from '@lucide/svelte/icons/x';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import {
    getErrorMessage,
    type NormalizedError,
    type SafeResult
  } from '#lib/shared/domain/index.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { Input, Button } from '#lib/components/index.ts';

  interface Props {
    open?: boolean;
    title: string;
    currentName?: string;
    onClose?: () => void;
    /** A failure that it returns is shown here */
    onRename?: (newName: string) => Promise<SafeResult<unknown> | void>;
    failureMessage?: (error: NormalizedError) => string;
  }

  let {
    open = $bindable(false),
    title,
    currentName = '',
    onClose,
    onRename,
    failureMessage = (failure) =>
      `${m.track_inventory_rename_toast_error()}: ${getErrorMessage(failure)}`
  }: Props = $props();

  let name = $state('');
  let submitting = $state(false);
  let isSubmitted = $state(false);
  let error = $state<string | null>(null);
  const isNameMissing = $derived(isSubmitted && !name.trim());

  $effect(() => {
    if (open) {
      name = currentName;
      // Prevent background scrolling
      const originalStyle = window.getComputedStyle(document.body).overflow;
      document.body.style.overflow = 'hidden';
      return () => {
        document.body.style.overflow = originalStyle;
      };
    }
  });

  function close() {
    open = false;
    isSubmitted = false;
    error = null;
    onClose?.();
  }

  /** Closes on user request, unless a rename is in progress */
  function handleClose() {
    if (submitting) return;
    close();
  }

  async function handleSubmit(e: SubmitEvent & { currentTarget: HTMLFormElement }) {
    e.preventDefault();
    isSubmitted = true;

    if (!name.trim()) {
      error = null;
      void focusFirstError(e.currentTarget);
      return;
    }

    if (name.trim() === currentName) {
      handleClose();
      return;
    }

    submitting = true;
    error = null;
    const result = await onRename?.(name.trim());
    submitting = false;
    if (result && !result.ok) error = failureMessage(result.error);
    else close();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && open) handleClose();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- Overlay -->
  <div
    class="fixed inset-0 z-[100] bg-black/80 backdrop-blur-md transition-all duration-300"
    onclick={handleClose}
    aria-hidden="true"
  ></div>

  <!-- Dialog -->
  <div
    class="fixed top-1/2 left-1/2 z-[101] w-full max-w-lg -translate-x-1/2 -translate-y-1/2 p-4"
    role="dialog"
    aria-modal="true"
    aria-labelledby="rename-modal-title"
  >
    <div
      class="flex flex-col overflow-hidden rounded-2xl border border-primary/20 bg-layout-surface shadow-2xl"
    >
      <div class="flex items-center justify-between border-b border-border p-6">
        <h2
          id="rename-modal-title"
          class="text-xl font-bold tracking-tight text-foreground uppercase"
        >
          {title}
        </h2>
        <button
          onclick={handleClose}
          type="button"
          aria-label={m.dialog_close_button()}
          class="rounded-lg p-2 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          disabled={submitting}
        >
          <X size={20} />
        </button>
      </div>

      <form novalidate onsubmit={handleSubmit} class="space-y-6 p-6">
        <div class="space-y-2">
          <label
            for="rename-inventory-input"
            class="ml-1 text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
          >
            {m.track_inventory_rename_field_name()}
          </label>
          <Input
            id="rename-inventory-input"
            bind:value={name}
            class="h-12 rounded-xl border-border bg-background text-foreground focus:border-border focus:ring-primary focus-visible:ring-0 focus-visible:ring-offset-0"
            disabled={submitting}
            required
            autofocus
            aria-invalid={isNameMissing ? 'true' : undefined}
            aria-describedby={isNameMissing ? 'rename-inventory-error' : undefined}
          />
          {#if isNameMissing}
            <p id="rename-inventory-error" class="text-xs text-destructive">
              {m.track_inventory_rename_validation_name()}
            </p>
          {/if}
        </div>

        {#if error}
          <div
            class="rounded-lg border border-destructive/20 bg-destructive/10 p-4 text-sm text-destructive"
          >
            {error}
          </div>
        {/if}

        <div class="flex justify-end gap-3 pt-4">
          <Button
            type="button"
            variant="ghost"
            onclick={handleClose}
            class="px-6 text-muted-foreground hover:bg-transparent hover:text-foreground"
            disabled={submitting}
          >
            {m.track_inventory_rename_cancel()}
          </Button>
          <Button
            type="submit"
            variant="rusty"
            class="h-12 min-w-[120px] px-8"
            disabled={submitting || name.trim() === currentName}
          >
            {#if submitting}
              <Loader2 size={18} class="mr-2 animate-spin" />
              <span>{m.create_inventory_saving()}</span>
            {:else}
              {m.track_inventory_rename_submit()}
            {/if}
          </Button>
        </div>
      </form>
    </div>
  </div>
{/if}
