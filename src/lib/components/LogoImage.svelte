<script lang="ts">
  import type { LogoReference } from '#lib/utils/logo-reference.ts';
  import { cn } from '#lib/utils.js';

  interface Props {
    logo: LogoReference;
    /** Only when the name is not next to the logo, which is decorative otherwise */
    label?: string | null;
    /** Sets the height; the width follows the logo */
    class?: string;
    'data-testid'?: string;
  }

  const { logo, label, class: className, 'data-testid': testId }: Props = $props();
</script>

<!-- The logos are made for white paper, in every theme -->
<span
  class={cn('inline-flex h-6 shrink-0 items-center rounded-sm bg-white p-1', className)}
  role={label ? 'img' : undefined}
  aria-label={label || undefined}
  title={label || undefined}
  aria-hidden={label ? undefined : 'true'}
  data-testid={testId}
>
  <svg viewBox="0 0 {logo.width} {logo.height}" class="h-full w-auto max-w-full" focusable="false">
    <use href="#{logo.symbolId}" />
  </svg>
</span>
