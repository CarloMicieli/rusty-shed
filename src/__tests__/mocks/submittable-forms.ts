import type { ActionResult, SubmitFunction } from '$app/forms';
import { page } from './sveltekit/state';

/**
 * A mock of `$app/forms` that hands the submits over, for tests of the real Superforms:
 * `vi.mock('$app/forms', () => import('<path to this file>'))`
 */
/** Superforms reads the result, which resets the form or shows its errors, from the page */
export async function applyAction(result: ActionResult) {
  if (result.type !== 'success' && result.type !== 'failure') return;
  Object.assign(page, { form: result.data, status: result.status });
}

export const deserialize = (data: string) => JSON.parse(data);

export function enhance(form: HTMLFormElement, submit: SubmitFunction) {
  const onSubmit = (event: SubmitEvent) => {
    event.preventDefault();
    void submit({
      action: new URL('http://localhost/'),
      formData: new FormData(form),
      formElement: form,
      controller: new AbortController(),
      submitter: event.submitter,
      cancel: () => {}
    });
  };
  form.addEventListener('submit', onSubmit);
  return { destroy: () => form.removeEventListener('submit', onSubmit) };
}
