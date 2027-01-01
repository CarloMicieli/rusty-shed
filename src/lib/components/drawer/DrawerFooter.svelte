<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { getDrawerFormId } from './drawer-form-id';

  interface Props {
    cancelLabel: string;
    submitLabel: string;
    onCancel: () => void;
    /** Only without a `DrawerForm`, which is submitted otherwise */
    onSubmit?: () => void;
    /** Makes the main button a link, for a form that can't be filled in yet */
    submitHref?: string;
    /** Another way to submit the `DrawerForm`, chosen just before it is submitted */
    alternative?: { label: string; onChoose: () => void };
    submitting?: boolean;
    isLoading?: boolean;
    disabled?: boolean;
    leading?: Snippet;
  }

  let {
    cancelLabel,
    submitLabel,
    onCancel,
    onSubmit,
    submitHref,
    alternative,
    submitting = false,
    isLoading = false,
    disabled = false,
    leading
  }: Props = $props();

  const formId = getDrawerFormId();
  const isFormButton = $derived(!onSubmit && !submitHref);
</script>

<div
  class="flex flex-wrap {leading
    ? 'justify-between'
    : 'justify-end'} items-center gap-3 border-t border-border px-4 py-3 sm:px-6 sm:py-4"
>
  {#if leading}
    <div>{@render leading()}</div>
  {/if}
  <div class="ml-auto flex flex-wrap justify-end gap-3">
    <Button type="button" variant="ghost" onclick={onCancel} disabled={submitting}>
      {cancelLabel}
    </Button>
    {#if alternative}
      <Button
        type="submit"
        form={formId}
        variant="outline"
        onclick={alternative.onChoose}
        disabled={submitting || isLoading || disabled}
      >
        {alternative.label}
      </Button>
    {/if}
    <Button
      type={isFormButton ? 'submit' : 'button'}
      form={isFormButton ? formId : undefined}
      href={submitHref}
      onclick={onSubmit}
      disabled={submitting || isLoading || disabled}
      class="rounded-sm bg-primary font-bebas font-bold text-primary-foreground shadow-xs hover:bg-primary/90"
    >
      {#if submitting}
        <span
          class="mr-2 inline-flex items-center gap-1 rounded-sm border border-primary/50 bg-background px-1.5 font-mono text-[10px]"
        >
          <span class="inline-block h-1.5 w-1.5 animate-pulse rounded-full bg-primary"></span>
        </span>
      {/if}
      {submitLabel}
    </Button>
  </div>
</div>
