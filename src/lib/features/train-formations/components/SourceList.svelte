<script lang="ts">
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { FormationSource } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    sources: FormationSource[];
    onAdd: () => void;
    onOpen: (source: FormationSource) => void;
    onEdit: (source: FormationSource) => void;
    onDelete: (source: FormationSource) => void;
  }

  const { sources, onAdd, onOpen, onEdit, onDelete }: Props = $props();
</script>

<section aria-labelledby="formation-sources">
  <div class="mb-2 flex items-center justify-between gap-4">
    <h2 id="formation-sources" class="text-xl font-semibold">{m.formations_sources()}</h2>
    <Button variant="outline" class="h-11 md:h-9" onclick={onAdd}>
      <Plus size={18} aria-hidden="true" />
      {m.formations_add_source()}
    </Button>
  </div>
  {#if sources.length === 0}
    <p class="text-sm text-muted-foreground">{m.formations_sources_hint()}</p>
  {:else}
    <ul class="divide-y divide-border border-y border-border">
      {#each sources as source (source.id)}
        {const editLabel = $derived(m.settings_library_edit_row({ name: source.title }))}
        {const deleteLabel = $derived(m.settings_library_delete_row({ name: source.title }))}
        <li class="flex items-center gap-2 py-2">
          <div class="min-w-0 flex-1 wrap-anywhere">
            {#if source.link}
              <button
                type="button"
                class="rounded-sm text-left text-[color:var(--primary-text,var(--primary))] outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
                title={source.link}
                onclick={() => onOpen(source)}
              >
                {source.title}
                <ExternalLink size={14} class="ml-1 inline" aria-hidden="true" />
                <span class="sr-only">({m.formations_source_opens_browser()})</span>
              </button>
            {:else}
              <p>{source.title}</p>
            {/if}
            {#if source.note}
              <p class="text-sm whitespace-pre-line text-muted-foreground">{source.note}</p>
            {/if}
          </div>
          <Button
            variant="ghost"
            size="icon"
            class="text-muted-foreground"
            aria-label={editLabel}
            title={editLabel}
            onclick={() => onEdit(source)}
          >
            <Pencil aria-hidden="true" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="text-muted-foreground"
            aria-label={deleteLabel}
            title={deleteLabel}
            onclick={() => onDelete(source)}
          >
            <Trash2 aria-hidden="true" />
          </Button>
        </li>
      {/each}
    </ul>
  {/if}
</section>
