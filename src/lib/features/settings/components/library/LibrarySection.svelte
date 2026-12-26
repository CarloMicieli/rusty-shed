<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Skeleton } from '#lib/components/ui/skeleton/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { QuickAddShell } from '#lib/components/drawer/index.ts';
  import QuickAddEntityForm from '#lib/features/quick-add/QuickAddEntityForm.svelte';
  import type { QuickAddTarget } from '#lib/features/quick-add/types.ts';
  import { libraryState } from '#lib/features/settings/LibraryState.svelte.ts';
  import { commands, type Manufacturer, type Seller } from '#lib/bindings.ts';
  import { getToastMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { normalizeError } from '#lib/shared/services/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import {
    getManufacturers,
    getSellers,
    type LibraryEntityRow
  } from '#lib/services/entityLibrary.ts';
  import { mapFormToUpdatePayload, mapSellerToForm } from '#lib/services/sellerAdapter.ts';
  import DeleteEntityDialog from './DeleteEntityDialog.svelte';
  import MergeEntityDialog from './MergeEntityDialog.svelte';
  import EntitySearch from './EntitySearch.svelte';
  import EntityTabs from './EntityTabs.svelte';

  let quickFormIntent = $state<'create' | 'edit'>('create');
  let quickAddTarget = $state<QuickAddTarget | null>(null);
  let editingRow = $state<LibraryEntityRow | null>(null);
  let pendingDeleteRow = $state<LibraryEntityRow | null>(null);
  let deleting = $state(false);
  let pendingMergeSourceRow = $state<LibraryEntityRow | null>(null);
  let pendingMergeTargetId = $state<string | null>(null);
  let merging = $state(false);
  let currentPage = $state(1);
  let itemsPerPage = $state(10);
  let previousPaginationResetKey = $state('');

  const query = $derived(libraryState.librarySearchQuery.trim().toLowerCase());

  const filteredManufacturers = $derived.by(() =>
    libraryState.libraryManufacturers.filter((row) =>
      `${row.name} ${row.countryCode ?? ''}`.toLowerCase().includes(query)
    )
  );

  const filteredSellers = $derived.by(() =>
    libraryState.librarySellers.filter((row) =>
      `${row.name} ${row.countryCode ?? ''}`.toLowerCase().includes(query)
    )
  );

  const mergeCandidates = $derived.by(() => {
    if (libraryState.libraryActiveTab === 'manufacturers') {
      return libraryState.libraryManufacturers;
    }
    return libraryState.librarySellers;
  });

  const visibleRows = $derived.by(() => {
    if (libraryState.libraryActiveTab === 'manufacturers') {
      return filteredManufacturers;
    }

    return filteredSellers;
  });

  const totalItems = $derived(visibleRows.length);
  const totalPages = $derived(Math.ceil(totalItems / itemsPerPage));
  const pageStart = $derived(totalItems === 0 ? 0 : (currentPage - 1) * itemsPerPage + 1);
  const pageEnd = $derived(totalItems === 0 ? 0 : Math.min(currentPage * itemsPerPage, totalItems));

  const paginatedRows = $derived.by(() =>
    visibleRows.slice((currentPage - 1) * itemsPerPage, currentPage * itemsPerPage)
  );

  const quickAddTitle = $derived.by(() => {
    if (quickFormIntent === 'edit') {
      if (quickAddTarget === 'manufacturer') return m.settings_library_edit_manufacturer_title();
      if (quickAddTarget === 'buyer') return m.settings_library_edit_buyer_title();
      return m.settings_library_edit_seller_title();
    }

    if (quickAddTarget === 'manufacturer') return m.settings_library_add_manufacturer_title();
    if (quickAddTarget === 'buyer') return m.settings_library_add_buyer_title();
    return m.settings_library_add_seller_title();
  });

  const quickSubmitLabel = $derived.by(() =>
    quickFormIntent === 'edit' ? m.settings_library_update_action() : m.quick_add_save()
  );

  const quickFormInitialValues = $derived.by(() => {
    if (!editingRow) {
      return {
        name: '',
        websiteUrl: '',
        countryCode: ''
      };
    }

    return {
      name: editingRow.name,
      websiteUrl: editingRow.websiteUrl ?? '',
      countryCode: editingRow.countryCode ?? ''
    };
  });

  const quickAddNames = $derived.by(() => {
    const editingId = editingRow?.id ?? null;

    if (quickAddTarget === 'manufacturer') {
      return libraryState.libraryManufacturers
        .filter((row) => row.id !== editingId)
        .map((row) => row.name);
    }

    const merged = [
      ...libraryState.librarySellers.filter((row) => row.id !== editingId).map((row) => row.name),
      ...libraryState.libraryBuyers.filter((row) => row.id !== editingId).map((row) => row.name)
    ];
    return [...new Set(merged)];
  });

  $effect(() => {
    const paginationResetKey = `${libraryState.libraryActiveTab}:${libraryState.librarySearchQuery}`;
    if (paginationResetKey !== previousPaginationResetKey) {
      previousPaginationResetKey = paginationResetKey;
      currentPage = 1;
    }
  });

  $effect(() => {
    if (totalPages > 0 && currentPage > totalPages) {
      currentPage = totalPages;
    }
  });

  async function loadLibraryRows(): Promise<void> {
    libraryState.libraryLoading = true;
    libraryState.libraryError = null;

    const [manufacturers, sellers] = await Promise.all([getManufacturers(), getSellers()]);

    // A seller is also a buyer
    const sellerRows = sellers.ok ? sellers.data : [];
    libraryState.setLibraryRows({
      manufacturers: manufacturers.ok ? manufacturers.data : [],
      sellers: sellerRows,
      buyers: sellerRows
    });

    const failed = [manufacturers, sellers].find((result) => !result.ok);
    if (failed && !failed.ok) libraryState.libraryError = getToastMessage(failed.error);

    libraryState.libraryLoading = false;
  }

  function openQuickAdd(): void {
    quickFormIntent = 'create';
    editingRow = null;

    if (libraryState.libraryActiveTab === 'manufacturers') {
      quickAddTarget = 'manufacturer';
      return;
    }

    quickAddTarget = 'seller';
  }

  function closeQuickAdd(): void {
    quickAddTarget = null;
    editingRow = null;
    quickFormIntent = 'create';
  }

  function openQuickEdit(row: LibraryEntityRow): void {
    quickFormIntent = 'edit';
    editingRow = row;

    if (libraryState.libraryActiveTab === 'manufacturers') {
      quickAddTarget = 'manufacturer';
      return;
    }

    quickAddTarget = 'seller';
  }

  function toLibraryRow(entity: Manufacturer | Seller): LibraryEntityRow {
    if ('sellerType' in entity) {
      return {
        id: entity.id,
        name: entity.name,
        countryCode: entity.address?.country ?? null,
        websiteUrl: entity.websiteUrl ?? null,
        usageCount: 0,
        isSystemSeeded: false,
        seller: mapSellerToForm(entity)
      };
    }

    return {
      id: entity.id,
      name: entity.name,
      countryCode: entity.countryCode ?? null,
      websiteUrl: entity.websiteUrl ?? null,
      usageCount: 0,
      isSystemSeeded: false
    };
  }

  function handleQuickAddSuccess(entity: Manufacturer | Seller): void {
    const row = toLibraryRow(entity);

    if (quickAddTarget === 'manufacturer') {
      libraryState.upsertLibraryManufacturer(row);
      toaster.success(
        quickFormIntent === 'edit'
          ? m.settings_library_update_success_manufacturer({ name: row.name })
          : m.settings_library_create_success_manufacturer({ name: row.name })
      );
      closeQuickAdd();
      return;
    }

    libraryState.upsertCanonicalParty(row);

    if (quickFormIntent === 'edit') {
      if (quickAddTarget === 'buyer') {
        toaster.success(m.settings_library_update_success_buyer({ name: row.name }));
      } else {
        toaster.success(m.settings_library_update_success_seller({ name: row.name }));
      }
    } else if (quickAddTarget === 'buyer') {
      toaster.success(m.settings_library_create_success_buyer({ name: row.name }));
    } else {
      toaster.success(m.settings_library_create_success_seller({ name: row.name }));
    }

    closeQuickAdd();
  }

  function handleQuickAddError(message: string): void {
    toaster.signal(m.signal_toast_title(), {
      description:
        quickFormIntent === 'edit'
          ? m.settings_library_update_error({ message })
          : m.settings_library_create_error({ message })
    });
  }

  function openDeleteDialog(row: LibraryEntityRow): void {
    pendingDeleteRow = row;
  }

  function closeDeleteDialog(): void {
    if (deleting) {
      return;
    }
    pendingDeleteRow = null;
  }

  function toDeleteErrorMessage(error: NormalizedError): string {
    // Only the text of the backend tells why it refused
    const lower = error.message.toLowerCase();

    if (lower.includes('protected')) {
      return m.settings_library_delete_error_protected();
    }

    if (lower.includes('in use')) {
      return m.settings_library_delete_error_in_use();
    }

    return m.settings_library_delete_error_generic({ message: getToastMessage(error) });
  }

  function openMergeDialog(row: LibraryEntityRow): void {
    pendingMergeSourceRow = row;
    pendingMergeTargetId = null;
  }

  function closeMergeDialog(): void {
    if (merging) {
      return;
    }
    pendingMergeSourceRow = null;
    pendingMergeTargetId = null;
  }

  function toMergeErrorMessage(error: NormalizedError): string {
    // Only the text of the backend tells why it refused
    const lower = error.message.toLowerCase();

    if (lower.includes('protected')) {
      return m.settings_library_merge_error_protected();
    }

    return m.settings_library_merge_error_generic({ message: getToastMessage(error) });
  }

  async function handleMergeConfirm(): Promise<void> {
    if (!pendingMergeSourceRow || !pendingMergeTargetId) {
      return;
    }

    merging = true;

    const source = pendingMergeSourceRow;
    const targetId = pendingMergeTargetId;
    try {
      const result =
        libraryState.libraryActiveTab === 'manufacturers'
          ? await commands.mergeManufacturers({ sourceId: source.id, targetId })
          : await commands.mergeSellers({ sourceId: source.id, targetId });

      if (libraryState.libraryActiveTab === 'manufacturers') {
        libraryState.mergeLibraryManufacturer(source.id);
      } else {
        libraryState.mergeCanonicalParty(source.id);
      }

      toaster.success(
        m.settings_library_merge_success({
          source: source.name,
          count: result.relinkedCount
        })
      );

      // closeMergeDialog() does nothing while a merge is running
      merging = false;
      closeMergeDialog();
      await loadLibraryRows();
      return;
    } catch (error) {
      toaster.signal(m.signal_toast_title(), {
        description: toMergeErrorMessage(normalizeError(error))
      });
      merging = false;
      return;
    }
  }

  async function handleDeleteConfirm(): Promise<void> {
    if (!pendingDeleteRow) {
      return;
    }

    deleting = true;

    const row = pendingDeleteRow;
    try {
      if (libraryState.libraryActiveTab === 'manufacturers') {
        await commands.deleteManufacturer(row.id);
      } else {
        await commands.deleteSeller(row.id);
      }

      if (libraryState.libraryActiveTab === 'manufacturers') {
        libraryState.removeLibraryManufacturer(row.id);
      } else {
        libraryState.removeCanonicalParty(row.id);
      }
      toaster.success(m.settings_library_delete_success({ name: row.name }));
      pendingDeleteRow = null;
      deleting = false;
      return;
    } catch (error) {
      toaster.signal(m.signal_toast_title(), {
        description: toDeleteErrorMessage(normalizeError(error))
      });
      deleting = false;
      return;
    }
  }

  async function handleQuickSubmit(values: {
    name: string;
    websiteUrl: string;
    countryCode: string;
  }): Promise<Manufacturer | Seller> {
    if (quickFormIntent !== 'edit' || !editingRow || !quickAddTarget) {
      throw new Error(m.settings_library_edit_error_missing_target());
    }

    if (quickAddTarget === 'manufacturer') {
      return commands.updateManufacturer({
        id: editingRow.id,
        name: values.name.trim(),
        websiteUrl: values.websiteUrl.trim() || null,
        countryCode: values.countryCode.trim().toUpperCase() || null
      });
    }

    // The update replaces the whole seller: start from the stored values the form doesn't show
    const payload = mapFormToUpdatePayload({
      sellerType: 'SHOP',
      ...editingRow.seller,
      id: editingRow.id,
      name: values.name.trim(),
      websiteUrl: values.websiteUrl.trim() || null,
      countryCode: values.countryCode.trim().toUpperCase() || null
    });

    return commands.updateSeller(payload);
  }

  onMount(() => {
    void loadLibraryRows();
  });
</script>

<section class="space-y-4" aria-label={m.settings_library_title()}>
  <div class="flex items-center justify-between gap-4">
    <p class="text-sm text-muted-foreground">{m.settings_library_subtitle()}</p>
    <Button variant="outline" onclick={openQuickAdd}>
      <Plus aria-hidden="true" />
      {m.settings_library_add_new()}
    </Button>
  </div>

  <EntitySearch
    value={libraryState.librarySearchQuery}
    onChange={(value) => libraryState.setLibrarySearchQuery(value)}
  />

  {#if libraryState.libraryError}
    <div
      class="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-destructive/50 bg-destructive/10 p-4 text-sm"
      role="alert"
    >
      <p>{libraryState.libraryError}</p>
      <Button variant="outline" onclick={() => void loadLibraryRows()}>
        {m.errors_retry_page()}
      </Button>
    </div>
  {/if}

  {#if libraryState.libraryLoading && mergeCandidates.length === 0}
    <div class="space-y-3" role="status" aria-label={m.settings_loading()}>
      {#each { length: 6 }, i (i)}
        <Skeleton class="h-12 w-full" />
      {/each}
    </div>
  {:else}
    <EntityTabs
      activeTab={libraryState.libraryActiveTab}
      onTabChange={(tab) => libraryState.setLibraryTab(tab)}
      onEdit={openQuickEdit}
      onDelete={openDeleteDialog}
      onMerge={openMergeDialog}
      rows={paginatedRows}
      {totalItems}
      {totalPages}
      {pageStart}
      {pageEnd}
      {currentPage}
      onPageChange={(page) => (currentPage = page)}
    />
  {/if}
</section>

<MergeEntityDialog
  open={pendingMergeSourceRow !== null}
  sourceName={pendingMergeSourceRow?.name ?? ''}
  sourceId={pendingMergeSourceRow?.id ?? ''}
  options={mergeCandidates}
  targetId={pendingMergeTargetId}
  {merging}
  onTargetChange={(value) => {
    pendingMergeTargetId = value;
  }}
  onOpenChange={(next) => {
    if (!next) {
      closeMergeDialog();
    }
  }}
  onConfirm={handleMergeConfirm}
/>

<DeleteEntityDialog
  open={pendingDeleteRow !== null}
  entityName={pendingDeleteRow?.name ?? ''}
  linkedCount={pendingDeleteRow?.usageCount ?? 0}
  {deleting}
  onOpenChange={(next) => {
    if (!next) {
      closeDeleteDialog();
    }
  }}
  onConfirm={handleDeleteConfirm}
/>

<QuickAddShell open={quickAddTarget !== null} title={quickAddTitle} onDismiss={closeQuickAdd}>
  {#if quickAddTarget}
    <QuickAddEntityForm
      target={quickAddTarget}
      mode="FULL"
      existingNames={quickAddNames}
      initialValues={quickFormInitialValues}
      submitLabel={quickSubmitLabel}
      onSubmit={quickFormIntent === 'edit' ? handleQuickSubmit : undefined}
      onSuccess={handleQuickAddSuccess}
      onCancel={closeQuickAdd}
      onError={handleQuickAddError}
    />
  {/if}

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
