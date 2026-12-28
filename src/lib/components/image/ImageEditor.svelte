<script lang="ts">
  import type { Snippet } from 'svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { clearCachedImage } from '#lib/state/image-cache.ts';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { chooseImage, type ChosenImage } from '#lib/state/images.ts';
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
    /** Whether a new image joins the others, instead of replacing this one */
    adds?: boolean;
    /** More buttons, before those that change the image */
    actions?: Snippet;
    onSave: (fileName: string, fileData: number[]) => Promise<SafeResult<unknown>>;
    onDelete: () => Promise<SafeResult<unknown>>;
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
    adds = false,
    actions,
    onSave,
    onDelete,
    onChanged,
    onError = (error) => toaster.error(error)
  }: Props = $props();

  let pending = $state.raw<ChosenImage | null>(null);
  let isChoosing = false;
  let confirmingDelete = $state(false);
  // Incremented after each upload, as the new file may have the path of the old one
  let version = $state(0);

  async function handleBrowse() {
    if (isChoosing) return;

    isChoosing = true;
    const chosen = await chooseImage(m.image_file_filter());
    isChoosing = false;
    if (chosen.ok) pending = chosen.data ?? pending;
    else if (chosen.error.kind === 'business_rule') onError(getErrorMessage(chosen.error));
    else onError(m.upload_error_unknown());
  }

  function handleDropped(file: File, src: string) {
    closeCrop();
    pending = {
      src,
      fileName: file.name,
      readOriginal: () => Promise.resolve({ ok: true, data: file })
    };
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
    const result = await onDelete();
    if (!result.ok) {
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
  {adds}
  {actions}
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
    readOriginal={pending.readOriginal}
    label={id ?? label}
    {isCover}
    {onSave}
    onSaved={handleSaved}
    onCancel={closeCrop}
  />
{/if}
