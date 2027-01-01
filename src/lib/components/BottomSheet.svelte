<script lang="ts">
  import type { Snippet } from 'svelte';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import { cn } from '#lib/utils.js';

  interface Props {
    open: boolean;
    title: string;
    onOpenChange?: (open: boolean) => void;
    /** Leaves the element with this id visible and usable: pressing it does not close the sheet */
    clearOf?: string;
    class?: string;
    children: Snippet;
    footer?: Snippet;
  }

  let {
    open = $bindable(false),
    title,
    onOpenChange,
    clearOf,
    class: className,
    children,
    footer
  }: Props = $props();

  function keepOpen(event: Event) {
    if (clearOf && event.target instanceof Element && event.target.closest(`#${clearOf}`)) {
      event.preventDefault();
    }
  }
</script>

<!-- Touch-first modal sheet. Focus trapping, Escape and labelling come from the dialog primitive. -->
<Dialog.Root bind:open {onOpenChange}>
  <Dialog.Content
    trapFocus={!clearOf}
    onInteractOutside={keepOpen}
    class={cn(
      'top-auto bottom-0 left-0 flex max-h-[90dvh] max-w-full translate-x-0 translate-y-0 flex-col gap-0 rounded-t-2xl rounded-b-none border-x-0 border-b-0 p-0 data-[state=closed]:zoom-out-100 data-[state=closed]:slide-out-to-bottom data-[state=open]:zoom-in-100 data-[state=open]:slide-in-from-bottom motion-reduce:animate-none! sm:max-w-full',
      className
    )}
  >
    <Dialog.Title class="px-4 py-5 pr-16 font-bebas text-3xl font-normal tracking-wide">
      {title}
    </Dialog.Title>
    <div class="min-h-0 flex-1 overflow-y-auto px-4 pb-6">
      {@render children()}
    </div>
    {#if footer}
      <div
        class="flex gap-3 border-t border-border px-4 pt-3 pb-[max(1rem,env(safe-area-inset-bottom))]"
      >
        {@render footer()}
      </div>
    {/if}
  </Dialog.Content>
</Dialog.Root>
