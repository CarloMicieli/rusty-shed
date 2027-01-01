<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import FormDialog from '#lib/components/FormDialog.svelte';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import { Input, Textarea, Button } from '#lib/components/index.ts';

  interface Props {
    open?: boolean;
    title: string;
    descriptionPlaceholder?: string;
    onClose?: () => void;
    /** A failure that it returns is shown here */
    onCreate?: (name: string, description: string) => Promise<SafeResult<unknown> | void>;
  }

  let {
    open = $bindable(false),
    title,
    descriptionPlaceholder,
    onClose,
    onCreate
  }: Props = $props();

  let name = $state('');
  let description = $state('');
  let submitting = $state(false);
  let error = $state<string | null>(null);

  function close() {
    open = false;
    name = '';
    description = '';
    error = null;
    onClose?.();
  }

  async function handleSubmit(e: Event) {
    e.preventDefault();

    if (!name.trim()) {
      error = m.track_inventory_create_validation_name();
      return;
    }

    submitting = true;
    error = null;
    const result = await onCreate?.(name.trim(), description.trim());
    submitting = false;
    if (result && !result.ok) {
      error = `${m.track_inventory_create_toast_error()}: ${getErrorMessage(result.error)}`;
      return;
    }
    close();
  }
</script>

<FormDialog
  {open}
  hasChanges={name.trim() !== '' || description.trim() !== ''}
  isBusy={submitting}
  onClose={close}
>
  {#snippet children({ requestClose })}
    <Dialog.Header>
      <Dialog.Title class="font-bebas text-2xl tracking-wider text-primary uppercase">
        {title}
      </Dialog.Title>
    </Dialog.Header>
    <form onsubmit={handleSubmit} class="space-y-6">
      <!-- Name field: stamped label + parchment input -->
      <div class="space-y-2">
        <label
          for="inventory-name"
          class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
        >
          {m.track_inventory_create_field_name()}
        </label>
        <Input
          id="inventory-name"
          bind:value={name}
          placeholder={m.create_inventory_name_placeholder()}
          class="h-12 rounded-sm border-border bg-background text-foreground placeholder:text-muted-foreground/60 focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-primary"
          disabled={submitting}
          required
          autofocus
        />
      </div>

      <!-- Description field: stamped label + parchment textarea -->
      <div class="space-y-2">
        <label
          for="inventory-desc"
          class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
        >
          {m.track_inventory_create_field_description()}
        </label>
        <Textarea
          id="inventory-desc"
          bind:value={description}
          placeholder={descriptionPlaceholder}
          class="min-h-[120px] resize-none rounded-sm border-border bg-background text-foreground placeholder:text-muted-foreground/60 focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-primary"
          disabled={submitting}
        />
      </div>

      {#if error}
        <div
          class="rounded-sm border border-destructive/30 bg-destructive/10 p-4 text-sm text-destructive"
        >
          {error}
        </div>
      {/if}

      <!-- Actions -->
      <div class="flex items-center justify-end gap-3 pt-4">
        <!-- Cancel Button: secondary/outline style -->
        <Button
          type="button"
          variant="outline"
          onclick={requestClose}
          class="rounded-sm border-border px-6 text-muted-foreground hover:bg-muted/30 hover:text-foreground"
          disabled={submitting}
        >
          {m.track_inventory_create_cancel()}
        </Button>

        <!-- Create Button: Brass mechanical lever -->
        <Button
          type="submit"
          variant="default"
          class="variant-steampunk-lever h-12 min-w-[140px] rounded-sm px-8 font-bebas text-lg uppercase shadow-inner"
          disabled={submitting || !name.trim()}
        >
          {#if submitting}
            <Loader2 size={18} class="mr-2 animate-spin" />
            <span>{m.create_inventory_saving()}</span>
          {:else}
            {m.track_inventory_create_submit()}
          {/if}
        </Button>
      </div>
    </form>
  {/snippet}
</FormDialog>
