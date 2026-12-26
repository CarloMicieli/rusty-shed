<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { homeDir } from '@tauri-apps/api/path';
  import { open } from '@tauri-apps/plugin-dialog';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { clearCachedImage } from '#lib/state/image-cache.ts';
  import { toaster } from '#lib/toaster.ts';
  import ImageCropDialog from './ImageCropDialog.svelte';
  import ImagePanel from './ImagePanel.svelte';

  interface Props {
    /** The id of what the image belongs to; missing while the image is only chosen, not stored */
    id?: string;
    imagePath?: string | null;
    /** The chosen image, when it is not stored yet */
    imageUrl?: string | null;
    alt: string;
    /** Accessible name of the whole panel */
    label?: string;
    editable?: boolean;
    /** Whether it is a portrait picture, such as the cover of a book */
    isCover?: boolean;
    /** A thumbnail that opens the full image, for headers */
    compact?: boolean;
    /** Rejects when the image could not be stored */
    onSave: (fileName: string, fileData: number[]) => Promise<void>;
    /** Rejects when the image could not be deleted */
    onDelete: () => Promise<void>;
    /** Called after the image was saved or deleted */
    onChanged?: (change: 'saved' | 'deleted') => Promise<void> | void;
    onError?: (error: string) => void;
  }

  const {
    id,
    imagePath = null,
    imageUrl = null,
    alt,
    label = alt,
    editable = false,
    isCover = false,
    compact = false,
    onSave,
    onDelete,
    onChanged,
    onError = (error) => toaster.error(error)
  }: Props = $props();

  let pending = $state.raw<{ src: string; fileName: string } | null>(null);
  let confirmingDelete = $state(false);
  // Incremented after each upload, as the new file may have the path of the old one
  let version = $state(0);

  async function handleBrowse() {
    try {
      const selected = await open({
        multiple: false,
        defaultPath: await homeDir().catch(() => undefined),
        filters: [{ name: m.image_file_filter(), extensions: ['jpg', 'jpeg', 'png', 'webp'] }]
      });
      if (typeof selected === 'string') {
        pending = {
          src: convertFileSrc(selected),
          fileName: selected.split(/[\\/]/).pop() ?? 'image.jpg'
        };
      }
    } catch (err) {
      console.error('File selection error:', err);
      onError(m.upload_error_unknown());
    }
  }

  function handleDropped(file: File, src: string) {
    closeCrop();
    pending = { src, fileName: file.name };
  }

  function closeCrop() {
    if (pending?.src.startsWith('blob:')) URL.revokeObjectURL(pending.src);
    pending = null;
  }

  function handleSaved() {
    closeCrop();
    if (id) clearCachedImage(id);
    version++;
    void onChanged?.('saved');
  }

  /** Asks first, unless there is nothing stored to lose */
  function handleDeleteRequest() {
    if (id) confirmingDelete = true;
    else void handleDelete();
  }

  async function handleDelete() {
    confirmingDelete = false;
    try {
      await onDelete();
    } catch (err) {
      console.error('Image deletion failed:', err);
      toaster.error(m.delete_image_error());
      return;
    }
    if (id) {
      clearCachedImage(id);
      toaster.success(m.image_deleted());
    }
    await onChanged?.('deleted');
  }
</script>

<ImagePanel
  {imagePath}
  {imageUrl}
  {alt}
  {label}
  {editable}
  {compact}
  {version}
  onBrowseImage={editable ? handleBrowse : undefined}
  onImageDropped={editable ? handleDropped : undefined}
  onDeleteImage={editable ? handleDeleteRequest : undefined}
  {onError}
/>

<AlertDialog.Root bind:open={confirmingDelete}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{m.confirm_delete_image_title()}</AlertDialog.Title>
      <AlertDialog.Description>{m.confirm_delete_image_description()}</AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
      <AlertDialog.Action onclick={() => void handleDelete()}>
        {m.delete_image()}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>

{#if pending}
  <ImageCropDialog
    imageSrc={pending.src}
    fileName={pending.fileName}
    label={id ?? label}
    {isCover}
    {onSave}
    onSaved={handleSaved}
    onCancel={closeCrop}
  />
{/if}
