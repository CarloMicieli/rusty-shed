<script lang="ts">
  import { cn } from '#lib/utils.ts';

  interface Props {
    id?: string;
    type?: string;
    min?: string | number;
    max?: string | number;
    step?: string | number;
    maxLength?: number;
    value?: string | number | null;
    placeholder?: string;
    disabled?: boolean;
    class?: string;
    'aria-invalid'?: boolean | 'true' | 'false';
    'aria-describedby'?: string;
    oninput?: (e: Event & { currentTarget: HTMLInputElement }) => void;
    onkeydown?: (e: KeyboardEvent & { currentTarget: HTMLInputElement }) => void;
  }

  let {
    class: className,
    value = $bindable<string | number | null>(''),
    oninput,
    ...rest
  }: Props = $props();
</script>

<input
  bind:value
  {oninput}
  class={cn(
    'flex h-11 w-full rounded-sm border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus-visible:border-primary/60 focus-visible:ring-1 focus-visible:ring-primary focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive sm:h-10',
    className
  )}
  {...rest}
/>
