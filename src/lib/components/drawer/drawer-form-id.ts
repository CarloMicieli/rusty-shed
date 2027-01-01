import { getContext, setContext } from 'svelte';

const KEY = Symbol('drawer-form-id');

/** The id of the form of a drawer, which its footer submits from outside of it */
export function setDrawerFormId(id: string): void {
  setContext(KEY, id);
}

export function getDrawerFormId(): string | undefined {
  return getContext(KEY);
}
