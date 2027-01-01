<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLFormAttributes } from 'svelte/elements';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getDrawerFormId } from './drawer-form-id';
  import DrawerLoadError from './DrawerLoadError.svelte';
  import DrawerLoading from './DrawerLoading.svelte';

  /** An `enhance` of Superforms can be attached in place of `onSubmit` */
  interface Props extends Omit<HTMLFormAttributes, 'id' | 'onsubmit' | 'novalidate' | 'children'> {
    /** Checks and saves the form. What it leaves marked as wrong gets the focus. */
    onSubmit?: () => unknown;
    /** What the form needs is being loaded, and takes its place */
    isLoading?: boolean;
    /** What the form needs could not be loaded */
    hasFailed?: boolean;
    failureMessage?: string;
    onRetry?: () => void;
    children: Snippet;
  }

  let {
    onSubmit,
    isLoading = false,
    hasFailed = false,
    failureMessage,
    onRetry,
    children,
    ...rest
  }: Props = $props();

  const id = getDrawerFormId();

  async function handleSubmit(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
    if (!onSubmit) return;
    event.preventDefault();
    // Another form may have opened this one
    event.stopPropagation();
    // Some fields are above the form, in the band of the drawer
    const drawer = event.currentTarget.closest<HTMLElement>('[role="dialog"]');
    await onSubmit();
    await focusFirstError(drawer ?? undefined);
  }
</script>

{#if isLoading}
  <DrawerLoading />
{:else if hasFailed}
  <DrawerLoadError message={failureMessage} onRetry={() => onRetry?.()} />
{:else}
  <!-- The footer has its submit button, which also lets Enter submit it -->
  <form {id} novalidate {...rest} onsubmit={handleSubmit}>
    {@render children()}
  </form>
{/if}
