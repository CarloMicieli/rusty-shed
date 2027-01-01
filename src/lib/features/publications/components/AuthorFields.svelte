<script lang="ts">
  import { tick } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import { Button, Input } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    /** Replaced as a whole: the form does not notice changes made inside of it */
    authors: string[];
    error?: string;
    disabled?: boolean;
  }

  let { authors = $bindable(), error, disabled = false }: Props = $props();

  const id = $props.id();

  function setAuthor(index: number, name: string) {
    authors = authors.map((author, other) => (other === index ? name : author));
  }

  async function addAuthor() {
    authors = [...authors, ''];
    await tick();
    document.getElementById(`${id}-${authors.length - 1}`)?.focus();
  }
</script>

<fieldset class="space-y-2" {disabled} aria-describedby={error ? `${id}-error` : undefined}>
  <legend class="text-[10px] font-bold text-muted-foreground uppercase">
    {m.publications_authors()} *
  </legend>
  {#each authors as author, index (index)}
    <div class="flex items-center gap-2">
      <Input
        id={`${id}-${index}`}
        class="h-11 rounded-sm bg-background sm:h-10"
        aria-label={m.publications_author_number({ number: index + 1 })}
        aria-invalid={error ? 'true' : undefined}
        bind:value={() => author, (name) => setAuthor(index, String(name ?? ''))}
      />
      {#if authors.length > 1}
        <Button
          variant="ghost"
          size="icon"
          class="size-11 shrink-0 md:size-9"
          aria-label={m.publications_author_remove({ number: index + 1 })}
          title={m.publications_author_remove({ number: index + 1 })}
          onclick={() => (authors = authors.filter((_, other) => other !== index))}
        >
          <X size={16} aria-hidden="true" />
        </Button>
      {/if}
    </div>
  {/each}
  {#if error}<p id={`${id}-error`} class="text-xs text-destructive">{error}</p>{/if}
  <Button variant="ghost" class="h-11 md:h-9" onclick={() => void addAuthor()}>
    <Plus size={16} aria-hidden="true" />
    {m.publications_author_add()}
  </Button>
</fieldset>
