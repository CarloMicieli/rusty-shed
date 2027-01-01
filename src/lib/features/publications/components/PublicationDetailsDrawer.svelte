<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import Check from '@lucide/svelte/icons/check';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { PublicationView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import LanguageFallbackBadge from '#lib/components/LanguageFallbackBadge.svelte';
  import { ProductImage } from '#lib/features/accessories/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { languageName, periodLabel, publicationTitle } from '../utils/publications';
  import StatusBadge from './StatusBadge.svelte';

  interface Props {
    /** The publication to show; the drawer is closed without one */
    item: PublicationView | null;
    onClose: () => void;
    onEdit: () => void;
    onDelete: () => void;
    onMarkOwned: () => void;
    onAddToWantList: () => void;
    /** Changes the date and notes that go with the current status */
    onEditOwnership: () => void;
    onRemoveOwnership: () => void;
    onEditPurchase: () => void;
    onRemovePurchase: () => void;
  }

  const {
    item,
    onClose,
    onEdit,
    onDelete,
    onMarkOwned,
    onAddToWantList,
    onEditOwnership,
    onRemoveOwnership,
    onEditPurchase,
    onRemovePurchase
  }: Props = $props();

  const title = $derived(item ? publicationTitle(item.publication) : '');
  const facts = $derived.by(() => {
    if (!item) return [];
    const { language, pages, coverPrice, details } = item.publication;
    const locale = regionalManager.locale;
    const specific: [string, string | null | undefined][] =
      details.type === 'BOOK'
        ? [
            [m.publications_authors(), details.authors.join(', ')],
            [m.publications_publisher(), details.publisher],
            [m.publications_isbn(), details.isbn],
            [m.publications_edition(), details.edition],
            [m.publications_publication_year(), details.publicationYear?.toString()]
          ]
        : [
            [m.publications_magazine(), details.series.name],
            [m.publications_publisher(), details.series.publisher],
            [m.publications_number(), details.number],
            [m.publications_period(), periodLabel(details.period, locale)]
          ];
    return [
      ...specific,
      [m.publications_language(), languageName(language, locale)],
      [m.publications_pages(), pages?.toString()],
      [
        m.publications_cover_price(),
        coverPrice && regionalManager.formatCurrencyWith(coverPrice.amount, coverPrice.currency)
      ]
    ].filter((fact): fact is [string, string] => Boolean(fact[1]));
  });
</script>

<DrawerShell open={item !== null} {onClose} labelledby="publication-details-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="publication-details-title"
      {title}
      subtitle={item?.publication.details.type === 'BOOK'
        ? m.publications_type_book()
        : m.publications_type_magazine()}
      icon={BookOpen}
      onClose={requestClose}
    />
  {/snippet}

  {#if item}
    {const { publication, description, ownership, purchase } = $derived(item)}
    <div class="space-y-6">
      <section class="space-y-1">
        <h3 class="text-sm text-muted-foreground">{m.publications_cover()}</h3>
        {#key publication.id}
          <ProductImage image={{ kind: 'publication', id: publication.id }} {title} />
        {/key}
      </section>

      <section class="space-y-3 rounded-sm border border-border p-4">
        {#if ownership}
          <div class="flex flex-wrap items-center gap-3">
            <StatusBadge status={ownership.status} />
            {#if ownership.acquiredAt}
              <span class="text-sm text-muted-foreground">
                {m.publications_acquired_at()}
                {regionalManager.formatDate(ownership.acquiredAt)}
              </span>
            {/if}
          </div>
          {#if ownership.notes}
            <p class="max-w-prose wrap-anywhere whitespace-pre-line">{ownership.notes}</p>
          {/if}
        {/if}
        <div class="flex flex-wrap gap-2">
          {#if ownership?.status !== 'OWNED'}
            <Button class="h-11 md:h-9" onclick={onMarkOwned}>
              <Check size={16} aria-hidden="true" />
              {m.publications_mark_owned()}
            </Button>
          {/if}
          {#if ownership}
            <Button variant="outline" class="h-11 md:h-9" onclick={onEditOwnership}>
              <Pencil size={16} aria-hidden="true" />
              {ownership.status === 'OWNED'
                ? m.publications_edit_owned()
                : m.publications_edit_wanted()}
            </Button>
            <Button variant="ghost" class="h-11 md:h-9" onclick={onRemoveOwnership}>
              {ownership.status === 'OWNED'
                ? m.publications_remove_owned()
                : m.publications_remove_wanted()}
            </Button>
          {:else}
            <Button variant="outline" class="h-11 md:h-9" onclick={onAddToWantList}>
              <Plus size={16} aria-hidden="true" />
              {m.publications_add_want_list()}
            </Button>
          {/if}
        </div>
      </section>

      {#if ownership?.status === 'OWNED'}
        <section class="space-y-3 rounded-sm border border-border p-4">
          <h3 class="text-sm text-muted-foreground">{m.publications_purchase()}</h3>
          {#if purchase}
            <p class="wrap-anywhere">
              <span class="font-semibold tabular-nums">
                {regionalManager.formatCurrencyWith(purchase.price.amount, purchase.price.currency)}
              </span>
              <span class="text-sm text-muted-foreground">
                {[purchase.sellerName, regionalManager.formatDate(purchase.purchaseDate)]
                  .filter(Boolean)
                  .join(' · ')}
              </span>
            </p>
          {/if}
          <div class="flex flex-wrap gap-2">
            <Button variant="outline" class="h-11 md:h-9" onclick={onEditPurchase}>
              {#if purchase}
                <Pencil size={16} aria-hidden="true" />
                {m.publications_purchase_edit()}
              {:else}
                <Plus size={16} aria-hidden="true" />
                {m.publications_purchase_add()}
              {/if}
            </Button>
            {#if purchase}
              <Button variant="ghost" class="h-11 md:h-9" onclick={onRemovePurchase}>
                {m.publications_purchase_remove()}
              </Button>
            {/if}
          </div>
        </section>
      {/if}

      {#if description}
        <section class="space-y-1">
          <div class="flex items-center gap-2">
            <h3 class="text-sm text-muted-foreground">{m.publications_description()}</h3>
            <LanguageFallbackBadge lang={description.lang} />
          </div>
          <p class="max-w-prose wrap-anywhere whitespace-pre-line" lang={description.lang}>
            {description.value}
          </p>
        </section>
      {/if}

      <dl class="grid gap-4 sm:grid-cols-2">
        {#each facts as [label, value] (label)}
          <div>
            <dt class="text-sm text-muted-foreground">{label}</dt>
            <dd class="wrap-anywhere">{value}</dd>
          </div>
        {/each}
      </dl>
    </div>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_close()}
      submitLabel={m.publications_edit()}
      onCancel={requestClose}
      onSubmit={onEdit}
    >
      {#snippet leading()}
        <Button variant="ghost" class="text-destructive" onclick={onDelete}>
          <Trash2 size={16} aria-hidden="true" />
          {m.publications_delete()}
        </Button>
      {/snippet}
    </DrawerFooter>
  {/snippet}
</DrawerShell>
