<script lang="ts">
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import { resolve } from '$app/paths';
  import { SvelteURLSearchParams } from 'svelte/reactivity';
  import { twMerge } from 'tailwind-merge';
  import { canGoBack } from '#lib/go-back.ts';

  type DetailBackPath = '/collection' | '/maintenance' | '/train-formations' | '/wishlists';

  interface Props {
    /** The page to open, unless `toOrigin` finds another */
    path: DetailBackPath;
    ariaLabel: string;
    query?: Record<string, string | null | undefined>;
    /** Returns to the page the user came from, for a page that opens from several others */
    toOrigin?: boolean;
    class?: string;
  }

  let { path, ariaLabel, query, toOrigin = false, class: className = '' }: Props = $props();

  const linkClass = $derived(
    twMerge(
      'flex h-10 w-10 items-center justify-center rounded-sm border border-border bg-card text-muted-foreground transition-colors hover:bg-background hover:text-foreground',
      className
    )
  );

  const queryString = $derived.by(() => {
    if (!query) return '';
    const params = new SvelteURLSearchParams();
    for (const [key, value] of Object.entries(query)) {
      if (value && value.trim().length > 0) {
        params.set(key, value);
      }
    }

    const search = params.toString();
    return search.length > 0 ? `?${search}` : '';
  });

  function handleClick(event: MouseEvent) {
    const isPlainClick =
      event.button === 0 && !(event.metaKey || event.ctrlKey || event.shiftKey || event.altKey);
    if (!toOrigin || !isPlainClick || !canGoBack()) return;
    event.preventDefault();
    history.back();
  }
</script>

<a
  href={queryString ? `${resolve(path)}${queryString}` : resolve(path)}
  aria-label={ariaLabel}
  class={linkClass}
  onclick={handleClick}
>
  <ChevronLeft size={22} />
</a>
