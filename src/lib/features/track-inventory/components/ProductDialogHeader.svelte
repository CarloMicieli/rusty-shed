<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import X from '@lucide/svelte/icons/x';
  import Settings2 from '@lucide/svelte/icons/settings-2';

  interface Props {
    title: string;
    onClose: () => void;
    disabled?: boolean;
  }

  let { title, onClose, disabled = false }: Props = $props();
</script>

<div class="flex items-center justify-between border-b border-border bg-background p-6">
  <div class="flex items-center gap-3">
    <div
      class="flex h-10 w-10 items-center justify-center rounded-xl border border-border bg-background text-muted-foreground"
    >
      <Settings2 size={20} />
    </div>
    <Dialog.Title class="text-xl font-bold tracking-tight text-foreground uppercase">
      {title}
    </Dialog.Title>
  </div>
  <button
    type="button"
    aria-label={m.dialog_close_button()}
    onclick={onClose}
    class="rounded-lg p-2 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
    {disabled}
  >
    <X size={20} />
  </button>
</div>
