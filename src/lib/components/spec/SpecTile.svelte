<script lang="ts">
  import type { Component } from 'svelte';
  import * as m from '#lib/paraglide/messages.js';
  import EditableValue from './EditableValue.svelte';
  import type { Field } from '#lib/utils/fields.ts';

  interface Props {
    field: Field;
    icon?: Component<{ class?: string }>;
    /** A sign used by the catalogues, such as "=" for direct current */
    symbol?: string;
    /** What the value means, for who does not know the term */
    explanation: string;
    class?: string;
  }

  const { field, icon: Icon, symbol, explanation, class: className }: Props = $props();

  const tooltipId = $props.id();
  const TOOLTIP_WIDTH = 256;

  let isHovered = $state(false);
  let isFocused = $state(false);
  let isDismissed = $state(false);
  let alignEnd = $state(false);
  const isShown = $derived((isHovered || isFocused) && !isDismissed);

  function show(event: Event & { currentTarget: HTMLElement }) {
    isDismissed = false;
    // Close to the edge of the window it would be cut off
    const { left } = event.currentTarget.getBoundingClientRect();
    alignEnd = left + TOOLTIP_WIDTH > window.innerWidth;
  }
</script>

<!-- Only shows the explanation, which screen readers get from aria-describedby -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class={[
    'relative inline-flex min-h-8 items-center gap-1.5 rounded-md border px-2.5 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring',
    field.value === null
      ? 'border-dashed border-border text-muted-foreground'
      : 'border-border bg-background text-foreground',
    className
  ]}
  data-testid="spec-{field.id}"
  role="group"
  aria-label={field.label}
  aria-describedby={field.edit ? undefined : tooltipId}
  tabindex={field.edit ? undefined : 0}
  onpointerenter={(event) => {
    isHovered = true;
    show(event);
  }}
  onpointerleave={() => (isHovered = false)}
  onpointerdown={() => (isDismissed = true)}
  onfocusin={(event) => {
    isFocused = true;
    show(event);
  }}
  onfocusout={() => (isFocused = false)}
  onkeydown={(event) => {
    if (event.key === 'Escape') isDismissed = true;
  }}
>
  {#if field.value !== null}
    {#if Icon}<Icon class="size-4 shrink-0 text-muted-foreground" />{/if}
    {#if symbol}
      <span class="font-mono text-muted-foreground" aria-hidden="true">{symbol}</span>
    {/if}
  {/if}
  <EditableValue
    {field}
    addLabel={m.spec_add_named({ name: field.label })}
    describedby={tooltipId}
  />
  <span
    id={tooltipId}
    role="tooltip"
    class={[
      isShown
        ? 'pointer-events-none absolute bottom-full z-50 mb-1.5 w-max max-w-64 rounded-md border border-border bg-popover px-3 py-2 text-xs text-popover-foreground shadow-md'
        : 'sr-only',
      isShown && (alignEnd ? 'right-0' : 'left-0')
    ]}
  >
    <span class="block font-semibold">{field.label}</span>
    {explanation}
  </span>
</div>
