<script lang="ts">
  import { onMount } from 'svelte';
  import FileUp from '@lucide/svelte/icons/file-up';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  import type { ImportState } from '../ImportState.svelte';
  import { importErrorMessage } from '../utils/import-error';

  interface Props {
    importer: ImportState;
  }

  const { importer }: Props = $props();

  let draggingOver = $state(false);

  const disabled = $derived(importer.isChoosing);

  onMount(() => importer.readDropped());

  const handleDragOver = (e: DragEvent) => {
    if (disabled) return;
    e.preventDefault();
    e.stopPropagation();
    draggingOver = true;
  };

  const handleDragLeave = (e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    draggingOver = false;
  };

  const handleDrop = (e: DragEvent) => {
    // Prevent browser navigation. The window tells the path, see `readDropped`.
    e.preventDefault();
    e.stopPropagation();
    draggingOver = false;
  };

  const handleClick = () => {
    if (!disabled) void importer.choose(m.import_file_filter());
  };

  const handleKeyDown = (e: KeyboardEvent) => {
    if (disabled) return;
    // Trigger on Enter or Space key
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      handleClick();
    }
  };
</script>

<div
  class={[
    'import-drop-zone flex min-h-72 flex-col items-center justify-center gap-3 rounded-lg border-2 border-dashed p-6 text-center transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring',
    draggingOver ? 'dragging border-primary bg-primary/10' : 'border-border bg-card/50',
    disabled ? 'disabled cursor-not-allowed opacity-60' : 'cursor-pointer hover:border-primary'
  ]}
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
  ondrop={handleDrop}
  onclick={handleClick}
  onkeydown={handleKeyDown}
  role="button"
  tabindex={disabled ? -1 : 0}
>
  <FileUp size={40} aria-hidden="true" class="text-muted-foreground" />
  <div>
    <h3 class="text-lg font-semibold">{m['import.dropzone.title']()}</h3>
    <p class="text-sm text-muted-foreground">{m['import.dropzone.subtitle']()}</p>
  </div>
  <Button
    onclick={(e: MouseEvent) => {
      e.stopPropagation();
      handleClick();
    }}
    type="button"
    {disabled}
  >
    {m['import.dropzone.select']()}
  </Button>
</div>
{#if importer.error}
  <p
    class="mt-4 rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm"
    role="alert"
  >
    {importErrorMessage(importer.error)}
  </p>
{/if}
