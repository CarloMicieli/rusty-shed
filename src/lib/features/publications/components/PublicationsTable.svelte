<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import Info from '@lucide/svelte/icons/info';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { Publication, PublicationView } from '#lib/bindings.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { loadPublicationImage } from '#lib/utils/model-image.ts';
  import { periodLabel, publicationTitle } from '../utils/publications';
  import StatusBadge from './StatusBadge.svelte';

  interface Props {
    items: PublicationView[];
    /** Accessible name of the table */
    label: string;
    onShow: (item: PublicationView) => void;
    onEdit: (item: PublicationView) => void;
    onDelete: (item: PublicationView) => void;
  }

  const { items, label, onShow, onEdit, onDelete }: Props = $props();

  const headClass =
    'border-b border-border px-3 py-2 text-left text-xs font-medium text-muted-foreground';
  const cellClass = 'border-b border-border px-3 py-2 align-middle';

  /** The line below the title */
  function subtitle({ details }: Publication): string {
    return details.type === 'BOOK'
      ? details.authors.join(', ')
      : periodLabel(details.period, regionalManager.locale);
  }

  /** What identifies it in a shop */
  function reference({ details }: Publication): string {
    return details.type === 'BOOK' ? (details.isbn ?? '') : details.number;
  }
</script>

<!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
<div class="@container w-full">
  <table class="w-full border-separate border-spacing-0 text-sm" aria-label={label}>
    <thead>
      <tr>
        <th scope="col" class={headClass}>{m.publications_title()}</th>
        <th scope="col" class="{headClass} hidden @2xl:table-cell">{m.publications_type()}</th>
        <th scope="col" class="{headClass} hidden @3xl:table-cell">
          {m.publications_isbn()} / {m.publications_number()}
        </th>
        <th scope="col" class="{headClass} hidden @lg:table-cell">{m.publications_status()}</th>
        <th scope="col" class="{headClass} w-16">
          <span class="sr-only">{m.publications_actions()}</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {#each items as item (item.publication.id)}
        {const { publication, ownership } = $derived(item)}
        {const title = $derived(publicationTitle(publication))}
        <tr class="hover:bg-muted/50">
          <!-- Long words may break, or they would push the table past a phone screen -->
          <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
            <div class="flex items-center gap-3">
              <ModelThumbnail
                modelId={publication.id}
                load={loadPublicationImage}
                icon={BookOpen}
                class="h-16 w-12 shrink-0"
              />
              <div class="min-w-0 space-y-0.5">
                <button
                  type="button"
                  class="min-h-11 cursor-pointer rounded-sm text-left outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-0"
                  onclick={() => onShow(item)}
                >
                  <span class="line-clamp-2 text-base font-medium text-foreground">{title}</span>
                </button>
                <span class="line-clamp-1 text-muted-foreground">{subtitle(publication)}</span>
                {#if ownership}
                  <span class="block @lg:hidden"><StatusBadge status={ownership.status} /></span>
                {/if}
              </div>
            </div>
          </th>
          <td class="{cellClass} hidden @2xl:table-cell">
            {publication.details.type === 'BOOK'
              ? m.publications_type_book()
              : m.publications_type_magazine()}
          </td>
          <td class="{cellClass} hidden font-mono @3xl:table-cell">{reference(publication)}</td>
          <td class="{cellClass} hidden @lg:table-cell">
            {#if ownership}<StatusBadge status={ownership.status} />{/if}
          </td>
          <td class="{cellClass} text-right">
            <ActionMenu
              label={`${m.publications_actions()}: ${title}`}
              actions={[
                { label: m.publications_show_details(), icon: Info, onSelect: () => onShow(item) },
                { label: m.publications_edit(), icon: Pencil, onSelect: () => onEdit(item) },
                {
                  label: m.publications_delete(),
                  icon: Trash2,
                  destructive: true,
                  onSelect: () => onDelete(item)
                }
              ]}
            />
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
