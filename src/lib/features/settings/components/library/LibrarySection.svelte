<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import { QuickAddShell } from '#lib/components/drawer/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Skeleton } from '#lib/components/ui/skeleton/index.ts';
  import { QuickAddEntityForm, type QuickAddEntity } from '#lib/features/quick-add/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { manufacturerHeadings, sellerHeadings } from '#lib/utils/favourite-options.ts';
  import type { LibraryEntityRow } from '../../library-types';
  import { getLibraryContext } from '../../LibraryState.svelte';
  import DeleteEntityDialog from './DeleteEntityDialog.svelte';
  import EntitySearch from './EntitySearch.svelte';
  import EntityTabs from './EntityTabs.svelte';
  import MergeEntityDialog from './MergeEntityDialog.svelte';

  const PAGE_SIZE = 10;

  const library = getLibraryContext();

  /** The open form: it adds a new one when there is no row */
  let form = $state.raw<{ row: LibraryEntityRow | null } | null>(null);
  let pendingDelete = $state.raw<LibraryEntityRow | null>(null);
  let deleting = $state(false);
  let pendingMerge = $state.raw<LibraryEntityRow | null>(null);
  let mergeTargetId = $state<string | null>(null);
  let merging = $state(false);
  let requestedPage = $state(1);

  const isManufacturer = $derived(library.tab === 'manufacturers');
  /** What the texts and the form of the open tab are about */
  const texts = {
    manufacturers: {
      target: 'manufacturer',
      addTitle: m.settings_library_add_manufacturer_title,
      editTitle: m.settings_library_edit_manufacturer_title,
      created: m.settings_library_create_success_manufacturer,
      updated: m.settings_library_update_success_manufacturer
    },
    railwayCompanies: {
      target: 'railwayCompany',
      addTitle: m.settings_library_add_railway_company_title,
      editTitle: m.settings_library_edit_railway_company_title,
      created: m.settings_library_create_success_railway_company,
      updated: m.settings_library_update_success_railway_company
    },
    sellers: {
      target: 'seller',
      addTitle: m.settings_library_add_seller_title,
      editTitle: m.settings_library_edit_seller_title,
      created: m.settings_library_create_success_seller,
      updated: m.settings_library_update_success_seller
    }
  } as const;
  const text = $derived(texts[library.tab]);
  const totalItems = $derived(library.visible?.length ?? 0);
  const totalPages = $derived(Math.ceil(totalItems / PAGE_SIZE));
  // The last page may be gone after a change
  const currentPage = $derived(Math.max(1, Math.min(requestedPage, totalPages)));
  const pageStart = $derived((currentPage - 1) * PAGE_SIZE);
  const pageRows = $derived(library.visible?.slice(pageStart, pageStart + PAGE_SIZE) ?? null);

  const formTitle = $derived(form?.row ? text.editTitle() : text.addTitle());
  const initialValues = $derived({
    name: form?.row?.name ?? '',
    websiteUrl: form?.row?.websiteUrl ?? '',
    countryCode: form?.row?.countryCode ?? ''
  });
  const otherNames = $derived(
    (library.rows ?? []).filter(({ id }) => id !== form?.row?.id).map(({ name }) => name)
  );

  onMount(() => {
    void library.load();
  });

  function handleSaved({ name }: QuickAddEntity): void {
    if (form?.row) {
      toaster.success(text.updated({ name }));
    } else {
      toaster.success(text.created({ name }));
      // The form creates it without the library
      void library.load();
    }
    form = null;
  }

  function showFailure(description: string): void {
    toaster.signal(m.signal_toast_title(), { description });
  }

  function deleteErrorMessage(error: NormalizedError): string {
    if (error.reason?.code === 'PROTECTED') return m.settings_library_delete_error_protected();
    if (error.reason?.code === 'IN_USE') return m.settings_library_delete_error_in_use();
    return m.settings_library_delete_error_generic({ message: getErrorMessage(error) });
  }

  function mergeErrorMessage(error: NormalizedError): string {
    return error.reason?.code === 'PROTECTED'
      ? m.settings_library_merge_error_protected()
      : m.settings_library_merge_error_generic({ message: getErrorMessage(error) });
  }

  async function toggleFavourite({ id, isFavourite }: LibraryEntityRow): Promise<void> {
    const result = await library.setFavourite(id, !isFavourite);
    if (!result.ok) {
      showFailure(m.settings_library_favourite_error({ message: getErrorMessage(result.error) }));
    }
  }

  async function handleDelete(): Promise<void> {
    if (!pendingDelete || deleting) return;

    const { id, name } = pendingDelete;
    deleting = true;
    const result = await library.delete(id);
    deleting = false;
    if (!result.ok) return showFailure(deleteErrorMessage(result.error));

    toaster.success(m.settings_library_delete_success({ name }));
    pendingDelete = null;
  }

  async function handleMerge(): Promise<void> {
    if (!pendingMerge || !mergeTargetId || merging) return;

    const { id, name } = pendingMerge;
    merging = true;
    const result = await library.merge(id, mergeTargetId);
    merging = false;
    if (!result.ok) return showFailure(mergeErrorMessage(result.error));

    toaster.success(
      m.settings_library_merge_success({ source: name, count: result.data.relinkedCount })
    );
    pendingMerge = null;
  }
</script>

<section class="space-y-4" aria-label={m.settings_library_title()}>
  <div class="flex items-center justify-between gap-4">
    <p class="text-sm text-muted-foreground">{m.settings_library_subtitle()}</p>
    <Button variant="outline" onclick={() => (form = { row: null })}>
      <Plus aria-hidden="true" />
      {m.settings_library_add_new()}
    </Button>
  </div>

  <EntitySearch
    value={library.query}
    onChange={(value) => {
      library.query = value;
      requestedPage = 1;
    }}
  />

  {#if library.error}
    <div
      class="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-destructive/50 bg-destructive/10 p-4 text-sm"
      role="alert"
    >
      <p>{getErrorMessage(library.error)}</p>
      <Button variant="outline" disabled={library.isLoading} onclick={() => void library.load()}>
        {m.errors_retry_page()}
      </Button>
    </div>
  {/if}

  {#if library.isLoading && !library.rows}
    <div class="space-y-3" role="status" aria-label={m.settings_loading()}>
      {#each { length: 6 }, i (i)}
        <Skeleton class="h-12 w-full" />
      {/each}
    </div>
  {:else}
    <EntityTabs
      activeTab={library.tab}
      onTabChange={(tab) => {
        library.tab = tab;
        requestedPage = 1;
      }}
      onEdit={(row) => (form = { row })}
      onDelete={(row) => (pendingDelete = row)}
      onMerge={(row) => {
        pendingMerge = row;
        mergeTargetId = null;
      }}
      onToggleFavourite={(row) => void toggleFavourite(row)}
      rows={pageRows}
      {totalItems}
      {totalPages}
      pageStart={pageStart + 1}
      pageEnd={Math.min(pageStart + PAGE_SIZE, totalItems)}
      {currentPage}
      onPageChange={(page) => (requestedPage = page)}
    />
  {/if}
</section>

<MergeEntityDialog
  open={pendingMerge !== null}
  sourceName={pendingMerge?.name ?? ''}
  sourceId={pendingMerge?.id ?? ''}
  options={library.rows ?? []}
  headings={isManufacturer ? manufacturerHeadings() : sellerHeadings()}
  targetId={mergeTargetId}
  {merging}
  onTargetChange={(id) => (mergeTargetId = id)}
  onOpenChange={(open) => {
    if (!open && !merging) pendingMerge = null;
  }}
  onConfirm={() => void handleMerge()}
/>

<DeleteEntityDialog
  open={pendingDelete !== null}
  entityName={pendingDelete?.name ?? ''}
  linkedCount={pendingDelete?.usageCount ?? 0}
  {deleting}
  onOpenChange={(open) => {
    if (!open && !deleting) pendingDelete = null;
  }}
  onConfirm={() => void handleDelete()}
/>

<QuickAddShell open={form !== null} title={formTitle} onDismiss={() => (form = null)}>
  {#if form}
    {const row = $derived(form.row)}
    <QuickAddEntityForm
      target={text.target}
      mode="FULL"
      existingNames={otherNames}
      {initialValues}
      submitLabel={row ? m.settings_library_update_action() : m.quick_add_save()}
      onSubmit={row ? (values) => library.update(row, values) : undefined}
      onSuccess={handleSaved}
      onCancel={() => (form = null)}
    />
  {/if}
</QuickAddShell>
