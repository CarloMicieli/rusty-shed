<script lang="ts">
  import { resolve } from '$app/paths';
  import X from '@lucide/svelte/icons/x';
  import Wrench from '@lucide/svelte/icons/wrench';
  import * as m from '#lib/paraglide/messages.js';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import { Button } from '#lib/components/index.ts';
  import { getMaintenanceState } from '../MaintenanceState.svelte';
  import RollingStockSelector from './RollingStockSelector.svelte';
  import { toaster } from '#lib/toaster.ts';

  interface Props {
    open: boolean;
    onClose: () => void;
  }

  const { open, onClose }: Props = $props();

  const maintenanceState = getMaintenanceState();

  let selectedRollingStockId = $state<string | null>(null);
  let hasNoVehicles = $state(false);
  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  const isFormValid = $derived(selectedRollingStockId !== null);

  async function handleSubmit() {
    if (!isFormValid || !selectedRollingStockId) return;

    isSubmitting = true;
    error = null;

    try {
      await maintenanceState.createMaintenanceCard(selectedRollingStockId);

      // Show success toast
      toaster.success({
        id: crypto.randomUUID(),
        title: m.maintenance_create_card_success(),
        duration: 3000
      });

      // Reset and close
      selectedRollingStockId = null;
      onClose();
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.toLowerCase().includes('already exists') || msg.toLowerCase().includes('conflict')) {
        error = m.maintenance_card_already_exists();
      } else {
        error = msg || m.maintenance_create_card_error();
      }
      console.error('[AddMaintenanceCardModal] Submit error:', err);
    } finally {
      isSubmitting = false;
    }
  }

  function handleClose() {
    selectedRollingStockId = null;
    error = null;
    onClose();
  }
</script>

<Dialog.Root
  {open}
  onOpenChange={(o) => {
    if (!o) handleClose();
  }}
>
  <Dialog.Content
    showCloseButton={false}
    class="max-w-md overflow-hidden rounded-2xl border-border bg-card p-0"
  >
    <!-- Background Context Icon -->
    <div class="pointer-events-none absolute -top-6 -right-6 text-foreground/5">
      <Wrench size={120} strokeWidth={1} />
    </div>

    <!-- Header -->
    <Dialog.Header class="flex-row items-center justify-between border-b border-border p-6">
      <div class="flex items-center gap-3">
        <div class="rounded-lg bg-primary/10 p-2 text-[color:var(--primary-text,var(--primary))]">
          <Wrench size={20} />
        </div>
        <Dialog.Title class="text-lg font-bold text-foreground">
          {m.maintenance_create_card_title()}
        </Dialog.Title>
      </div>
      <button
        type="button"
        class="text-muted-foreground transition-colors hover:text-foreground"
        onclick={handleClose}
        aria-label={m.dialog_close_button()}
      >
        <X size={20} />
      </button>
    </Dialog.Header>

    <!-- Form -->
    <form
      onsubmit={(e) => {
        e.preventDefault();
        handleSubmit();
      }}
      class="space-y-6 p-6"
    >
      <div class="space-y-4">
        <RollingStockSelector
          bind:selectedId={selectedRollingStockId}
          bind:isEmpty={hasNoVehicles}
        />

        {#if error}
          <div
            class="rounded-lg border border-destructive/20 bg-destructive/10 p-3 text-xs text-destructive"
          >
            {error}
          </div>
        {/if}

        {#if !isFormValid && !hasNoVehicles}
          <p class="text-xs font-medium text-muted-foreground">
            {m.maintenance_create_card_validation()}
          </p>
        {/if}
      </div>

      <!-- Actions -->
      <div class="flex items-center justify-end gap-4 border-t border-border pt-6">
        <Button
          variant="ghost"
          onclick={handleClose}
          class="text-muted-foreground hover:text-foreground"
        >
          {m.maintenance_create_card_cancel()}
        </Button>
        {#if hasNoVehicles}
          <Button variant="rusty" href={resolve('collection')}>
            {m.maintenance_create_card_open_collection()}
          </Button>
        {:else}
          <Button
            type="submit"
            variant="rusty"
            disabled={!isFormValid || isSubmitting}
            class="min-w-[120px]"
          >
            {#if isSubmitting}
              <span
                class="mr-2 h-4 w-4 animate-spin rounded-full border-2 border-current border-t-transparent"
              ></span>
              {m.app_loading()}
            {:else}
              {m.maintenance_create_card_submit()}
            {/if}
          </Button>
        {/if}
      </div>
    </form>
  </Dialog.Content>
</Dialog.Root>
