/**
 * Reactive stand-in for $app/state. Tests change it with Object.assign.
 */
export const page = $state({
  // Replaced as a whole, never changed in place
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  url: new URL('http://localhost/'),
  params: {},
  route: { id: null },
  status: 200,
  error: null,
  data: {},
  state: {},
  form: undefined
});

export const navigating = $state({ from: null, to: null, type: null });

export const updated = $state({ current: false });
