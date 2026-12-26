<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { homeDir } from '@tauri-apps/api/path';
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import FileUp from '@lucide/svelte/icons/file-up';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  let draggingOver = $state(false);

  interface Props {
    onFileSelected?: (path: string) => Promise<void>;
    disabled?: boolean;
    error?: string;
  }

  const { onFileSelected = async () => {}, disabled = false, error }: Props = $props();

  // Use Tauri's native drag-drop event to get absolute file paths.
  // DOM DataTransfer File objects do not have reliable .path properties.
  $effect(() => {
    let cleanup = () => {};
    let active = true;

    getCurrentWebviewWindow()
      .onDragDropEvent((event) => {
        if (!active || disabled || event.payload.type !== 'drop') return;
        const paths = (event.payload as { type: 'drop'; paths: string[] }).paths;
        if (paths.length > 0) {
          onFileSelected(paths[0]);
        }
      })
      .then((unlisten) => {
        if (active) cleanup = unlisten;
        else unlisten();
      });

    return () => {
      active = false;
      cleanup();
    };
  });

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
    // Prevent browser navigation. Path extraction is handled by onDragDrop above.
    e.preventDefault();
    e.stopPropagation();
    draggingOver = false;
  };

  const handleClick = async () => {
    if (disabled) return;
    const path = await open({
      multiple: false,
      defaultPath: await homeDir(),
      filters: [{ name: 'Archive', extensions: ['zip', 'tar.gz', 'tgz'] }]
    });
    if (path) {
      await onFileSelected(path as string);
    }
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
{#if error}
  <p
    class="mt-4 rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm"
    role="alert"
  >
    {error}
  </p>
{/if}
