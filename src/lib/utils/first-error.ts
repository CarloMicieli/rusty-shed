import { tick } from 'svelte';

/**
 * Scrolls to the first field with an error and moves the focus to it. Superforms does it for the
 * forms that it submits, but not for the ones that only validate, such as those of the drawers.
 */
export async function focusFirstError(form: HTMLElement | undefined): Promise<void> {
  // The fields are marked as wrong once the errors are on screen
  await tick();
  const fields = form?.querySelectorAll<HTMLElement>('[aria-invalid="true"], [data-invalid]');
  // Those of the other tabs are in the page, but can't take the focus
  const field = [...(fields ?? [])].find((candidate) => !candidate.closest('[hidden]'));
  if (!field) return;
  // In the middle, as the message is below the field
  field.scrollIntoView({ block: 'center' });
  field.focus({ preventScroll: true });
}
