const FIELDS =
  'input:not([type="hidden"], [type="file"]), textarea, select, button, [contenteditable="true"]';

/** Buttons that choose a value, such as a list or a date, have a label as the other fields */
function isField(element: HTMLElement): boolean {
  if (element.matches(':disabled, [tabindex="-1"], [hidden]')) return false;
  if (element.closest('[aria-hidden="true"]')) return false;
  return !(element instanceof HTMLButtonElement) || element.labels.length > 0;
}

/** The first field of a form that can take the focus */
export function findFirstField(container: HTMLElement): HTMLElement | null {
  const fields = Array.from(container.querySelectorAll<HTMLElement>(FIELDS)).filter(isField);
  const first = fields.at(0) ?? null;
  if (!(first instanceof HTMLInputElement) || first.type !== 'radio') return first;
  // As Tab does, goes to the option in use
  const isInUse = (field: HTMLElement) =>
    field instanceof HTMLInputElement && field.name === first.name && field.checked;
  return fields.find(isInUse) ?? first;
}

/**
 * Focuses the first field, also when it appears or is enabled later because the form loads its
 * lists first: until then the focus is on the next one. It stops as soon as the user does
 * something, or the focus is moved by something else. Returns how to stop it.
 */
export function focusFirstField(container: HTMLElement): () => void {
  let focused = document.activeElement;
  const observer = new MutationObserver(focus);
  const listeners = new AbortController();

  function stop() {
    observer.disconnect();
    listeners.abort();
  }

  function focus() {
    const { activeElement, body } = document;
    // The body has the focus when the field that had it was removed or disabled
    if (activeElement !== focused && activeElement !== body) return stop();
    const field = findFirstField(container);
    if (!field || field === activeElement) return;
    field.focus();
    focused = document.activeElement;
  }

  for (const event of ['keydown', 'pointerdown']) {
    document.addEventListener(event, stop, { capture: true, signal: listeners.signal });
  }
  observer.observe(container, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ['disabled']
  });
  focus();
  return stop;
}
