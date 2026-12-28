<script lang="ts">
  import { tick } from 'svelte';
  import Check from '@lucide/svelte/icons/check';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Tags from '@lucide/svelte/icons/tags';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import X from '@lucide/svelte/icons/x';
  import type { FormationCategoryView } from '#lib/bindings.ts';
  import {
    DrawerHeader,
    DrawerInput,
    DrawerShell,
    FormInput
  } from '#lib/components/drawer/index.ts';
  import { Badge, Button } from '#lib/components/index.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { categoryName } from '../utils/category-name';

  interface Props {
    categories: FormationCategoryView[];
    onCreate: (name: string) => Promise<SafeResult<unknown>>;
    onRename: (id: string, name: string) => Promise<SafeResult<unknown>>;
    onDelete: (id: string) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { categories, onCreate, onRename, onDelete, onClose }: Props = $props();

  // The limit of the backend
  const MAX_NAME_LENGTH = 80;

  let newName = $state('');
  let edited = $state<{ id: string; name: string } | null>(null);
  let toDelete = $state.raw<FormationCategoryView | null>(null);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let list = $state<HTMLUListElement | null>(null);

  /** The ones of the user come first, as only they can be changed */
  const sorted = $derived(
    categories
      .map((category) => ({ ...category, label: categoryName(category) }))
      .sort((a, b) => Number(b.is_custom) - Number(a.is_custom) || a.label.localeCompare(b.label))
  );
  const hasChanges = $derived(
    newName.trim() !== '' ||
      (edited !== null && edited.name !== categories.find(({ id }) => id === edited?.id)?.name)
  );

  async function save(change: () => Promise<SafeResult<unknown>>): Promise<boolean> {
    if (isSaving) return false;
    isSaving = true;
    error = null;
    const result = await change();
    isSaving = false;
    if (!result.ok) error = getErrorMessage(result.error);
    return result.ok;
  }

  async function create(event: SubmitEvent) {
    event.preventDefault();
    const name = newName.trim();
    if (name && (await save(() => onCreate(name)))) newName = '';
  }

  async function rename(event: SubmitEvent) {
    event.preventDefault();
    if (!edited) return;
    const { id } = edited;
    const name = edited.name.trim();
    if (name && (await save(() => onRename(id, name)))) await stopEditing();
  }

  async function startEditing({ id, name }: FormationCategoryView) {
    error = null;
    edited = { id, name };
    await tick();
    list?.querySelector('input')?.select();
  }

  /** The focus goes back to the button that started it */
  async function stopEditing() {
    const id = edited?.id;
    edited = null;
    await tick();
    list?.querySelector<HTMLElement>(`[data-rename="${CSS.escape(id ?? '')}"]`)?.focus();
  }

  async function confirmDelete() {
    const category = toDelete;
    toDelete = null;
    if (category) await save(() => onDelete(category.id));
  }
</script>

<DrawerShell open {onClose} {error} {hasChanges} size="md" labelledby="categories-title">
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="categories-title"
      title={m.formations_categories()}
      subtitle={m.formations_page_title()}
      icon={Tags}
      onClose={requestClose}
    />
  {/snippet}

  <div class="space-y-6">
    <form class="flex items-end gap-3" novalidate onsubmit={(event) => void create(event)}>
      <div class="min-w-0 flex-1">
        <FormInput
          id="new-category"
          label={m.formations_new_category()}
          maxLength={MAX_NAME_LENGTH}
          bind:value={newName}
        />
      </div>
      <Button type="submit" class="h-10" disabled={isSaving || newName.trim() === ''}>
        {m.app_add()}
      </Button>
    </form>

    <ul bind:this={list} class="divide-y divide-border rounded-lg border border-border">
      {#each sorted as category (category.id)}
        <li class="flex min-h-14 items-center gap-2 px-4 py-2">
          {#if edited?.id === category.id}
            <form
              class="flex min-w-0 flex-1 items-center gap-2"
              novalidate
              onsubmit={(event) => void rename(event)}
            >
              <label for="rename-category" class="sr-only">
                {m.formations_rename_category({ name: category.label })}
              </label>
              <DrawerInput
                class="min-w-0 flex-1"
                id="rename-category"
                maxLength={MAX_NAME_LENGTH}
                bind:value={edited.name}
                onkeydown={(event) => {
                  if (event.key !== 'Escape') return;
                  // Escape would close the drawer too
                  event.stopPropagation();
                  void stopEditing();
                }}
              />
              <Button
                type="submit"
                size="icon"
                aria-label={m.common_save()}
                title={m.common_save()}
                disabled={isSaving || edited.name.trim() === ''}
              >
                <Check aria-hidden="true" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                aria-label={m.common_cancel()}
                title={m.common_cancel()}
                onclick={() => void stopEditing()}
              >
                <X aria-hidden="true" />
              </Button>
            </form>
          {:else}
            <span class="min-w-0 flex-1 text-sm wrap-anywhere">{category.label}</span>
            {#if category.is_custom}
              {const renameLabel = $derived(m.formations_rename_category({ name: category.label }))}
              {const deleteLabel = $derived(
                m.settings_library_delete_row({ name: category.label })
              )}
              <Button
                variant="ghost"
                size="icon"
                class="text-muted-foreground"
                data-rename={category.id}
                aria-label={renameLabel}
                title={renameLabel}
                disabled={isSaving}
                onclick={() => void startEditing(category)}
              >
                <Pencil aria-hidden="true" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                class="text-muted-foreground"
                aria-label={deleteLabel}
                title={deleteLabel}
                disabled={isSaving}
                onclick={() => (toDelete = category)}
              >
                <Trash2 aria-hidden="true" />
              </Button>
            {:else}
              <Badge variant="secondary">{m.formations_category_built_in()}</Badge>
            {/if}
          {/if}
        </li>
      {/each}
    </ul>
  </div>

  {#snippet footer({ requestClose })}
    <div class="flex justify-end border-t border-border px-4 py-3">
      <Button class="h-11 md:h-9" onclick={requestClose}>{m.formations_done()}</Button>
    </div>
  {/snippet}
</DrawerShell>

{#if toDelete}
  <AlertDialog.Root open onOpenChange={(open) => !open && (toDelete = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.formations_delete_category()}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.settings_library_delete_confirm_message({ name: toDelete.name })}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void confirmDelete()}>
          {m.common_delete()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
