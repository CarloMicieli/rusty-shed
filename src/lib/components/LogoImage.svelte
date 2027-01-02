<script lang="ts">
  import { logoHeight, type LogoReference } from '#lib/utils/logo-reference.ts';
  import { cn } from '#lib/utils.js';

  interface Props {
    logo: LogoReference;
    /** The name that the logo stands for. Without it, the logo is decorative. */
    label: string | null | undefined;
    /** Sets the height of the space; a wide logo is lower, to look as big as the others */
    class?: string;
    'data-testid'?: string;
  }

  const { logo, label, class: className, 'data-testid': testId }: Props = $props();
</script>

<span
  class={cn('inline-flex h-6 shrink-0 items-center', className)}
  role={label ? 'img' : undefined}
  aria-label={label || undefined}
  title={label || undefined}
  aria-hidden={label ? undefined : 'true'}
  data-testid={testId}
>
  <svg
    viewBox="0 0 {logo.width} {logo.height}"
    class="w-auto max-w-full"
    style:height="{logoHeight(logo)}%"
    focusable="false"
  >
    <use href="#{logo.symbolId}" />
  </svg>
</span>
