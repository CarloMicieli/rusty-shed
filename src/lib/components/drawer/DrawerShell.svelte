<script lang="ts" module>
  /** The open drawers, the one on top last */
  const openDrawers: symbol[] = [];
</script>

<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { guardNavigation } from '#lib/navigation-guard.ts';
  import { isMobilePlatform } from '#lib/platform.ts';
  import { focusFirstField } from '#lib/utils/first-field.ts';
  import { setDrawerFormId } from './drawer-form-id';

  interface Props {
    open: boolean;
    onClose: () => void;
    /** `md` for short forms; `lg` is as wide as a drawer can be */
    size?: 'md' | 'lg';
    hasChanges?: boolean;
    labelledby?: string;
    header: Snippet<[{ requestClose: () => void }]>;
    children: Snippet;
    footer: Snippet<[{ requestClose: () => void }]>;
    stickyBand?: Snippet;
    /** Why the last action failed, shown above the footer */
    error?: string | null;
    discardTitle?: string;
    discardDescription?: string;
    discardConfirm?: string;
    discardCancel?: string;
  }

  let {
    open,
    onClose,
    size = 'lg',
    hasChanges = false,
    labelledby,
    header,
    children,
    footer,
    stickyBand,
    error = null,
    discardTitle,
    discardDescription,
    discardConfirm,
    discardCancel
  }: Props = $props();

  const uid = $props.id();
  setDrawerFormId(`${uid}-form`);

  let showDiscardDialog = $state(false);
  /** What the keyboard of a phone covers at the bottom of the window */
  let keyboardInset = $state(0);
  let panelElement: HTMLDivElement | null = $state(null);
  let contentElement: HTMLDivElement | null = $state(null);
  let discardElement: HTMLDivElement | null = $state(null);
  /** Goes on to the page that was requested while the drawer had changes */
  let leavePage: (() => void) | null = null;
  const drawer = Symbol('drawer');

  /** Only changes when the drawer opens or closes, not each time the parent works out `open` */
  const isOpen = $derived(open);

  const sizeClass = $derived(size === 'md' ? 'max-w-lg' : 'max-w-160');

  $effect(() => {
    if (!isOpen) return;
    openDrawers.push(drawer);
    return () => {
      openDrawers.splice(openDrawers.indexOf(drawer), 1);
    };
  });

  $effect(() => {
    const viewport = window.visualViewport;
    if (!isOpen || !viewport) return;
    const measure = () => {
      // A page that was zoomed in shows less of itself, too
      keyboardInset =
        viewport.scale > 1
          ? 0
          : Math.max(0, window.innerHeight - viewport.height - viewport.offsetTop);
    };
    measure();
    viewport.addEventListener('resize', measure);
    viewport.addEventListener('scroll', measure);
    return () => {
      viewport.removeEventListener('resize', measure);
      viewport.removeEventListener('scroll', measure);
    };
  });

  $effect(() => {
    let opener: Element | null = null;
    let stopWaiting: (() => void) | null = null;
    if (isOpen) {
      const mainElement = document.querySelector('main');
      document.body.style.overflow = 'hidden';
      if (mainElement) mainElement.style.overflow = 'hidden';
      void tick().then(() => {
        if (!panelElement || !contentElement) return;
        // By now a menu that opened the drawer has closed, and its button has the focus again
        opener = document.activeElement;
        // A field would open the keyboard of a phone over the form
        if (isMobilePlatform()) {
          panelElement.focus();
          return;
        }
        // Drawers that only show details have no field
        const control = panelElement.querySelector<HTMLElement>(
          'button:not([disabled]), [tabindex]:not([tabindex="-1"])'
        );
        (control ?? panelElement).focus();
        stopWaiting = focusFirstField(contentElement);
      });
    }
    return () => {
      stopWaiting?.();
      // Also when the drawer is removed instead of closed
      if (opener instanceof HTMLElement) opener.focus();
      // The drawer below, if any, still needs the page behind it to stay put
      if (openDrawers.length > 0) return;
      const mainElement = document.querySelector('main');
      document.body.style.overflow = '';
      if (mainElement) mainElement.style.overflow = '';
    };
  });

  $effect(() => {
    if (!isOpen) return;
    return guardNavigation({
      hasChanges: () => {
        commitFocusedField();
        return hasChanges;
      },
      ask: (leave) => {
        leavePage = leave;
        showDiscardDialog = true;
      }
    });
  });

  /** Some fields, such as prices, take what was typed only when they lose the focus */
  function commitFocusedField() {
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  }

  function handleCloseRequest() {
    if (hasChanges) {
      showDiscardDialog = true;
    } else {
      onClose();
    }
  }

  function handleDiscardConfirm() {
    const leave = leavePage;
    leavePage = null;
    showDiscardDialog = false;
    onClose();
    // Once the drawer is closed, nothing holds the navigation any more
    if (leave) void tick().then(leave);
  }

  function handleDiscardCancel() {
    leavePage = null;
    showDiscardDialog = false;
    void tick().then(() => panelElement?.focus());
  }

  function handleKeydown(e: KeyboardEvent) {
    // Menus, dialogs and drawers opened from this one come first
    if (e.defaultPrevented || openDrawers.at(-1) !== drawer) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      if (showDiscardDialog) {
        handleDiscardCancel();
        return;
      }
      commitFocusedField();
      handleCloseRequest();
    }
    if (e.key !== 'Tab') return;

    const container = showDiscardDialog ? discardElement : panelElement;
    if (!container) return;

    const focusable = Array.from(
      container.querySelectorAll<HTMLElement>(
        'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'
      )
    ).filter((element) => !element.hasAttribute('hidden'));

    if (focusable.length === 0) {
      e.preventDefault();
      container.focus();
      return;
    }

    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (e.shiftKey && (document.activeElement === first || document.activeElement === container)) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- Overlay. The space between the parts of a page would keep it from reaching the bottom. -->
  <div
    class="fixed inset-0 z-40 m-0 bg-black/60 backdrop-blur-sm"
    onclick={handleCloseRequest}
    role="presentation"
  ></div>

  <!-- Drawer panel -->
  <div
    bind:this={panelElement}
    tabindex="-1"
    class="fixed right-0 bottom-0 left-0 z-50 flex h-[85dvh] w-full flex-col rounded-t-lg border-t-2 border-primary bg-card shadow-2xl transition-transform duration-300 sm:inset-y-0 sm:left-auto sm:h-full {sizeClass} sm:translate-x-0 sm:rounded-none sm:border-t-0 sm:border-l-2"
    style:padding-bottom={keyboardInset > 0 ? `${keyboardInset}px` : undefined}
    role="dialog"
    aria-modal="true"
    aria-labelledby={labelledby}
  >
    <!-- Sticky header -->
    <div class="border-b border-border">
      {@render header({ requestClose: handleCloseRequest })}
    </div>

    <!-- In small windows the band scrolls with the body, as it would leave little room for it -->
    <div bind:this={contentElement} class="flex min-h-0 flex-1 flex-col max-sm:overflow-y-auto">
      <!-- Optional sticky band (e.g. batch fields) -->
      {#if stickyBand}
        <div class="shrink-0 border-b border-border">
          {@render stickyBand()}
        </div>
      {/if}

      <!-- Body -->
      <div class="p-4 max-sm:shrink-0 sm:min-h-0 sm:flex-1 sm:overflow-y-auto">
        {@render children()}
      </div>
    </div>

    <!-- Outside the scrollable body, so that it's visible wherever the form is scrolled to -->
    {#if error}
      <div
        role="alert"
        class="flex max-h-32 shrink-0 gap-2 overflow-y-auto border-t border-destructive bg-destructive/10 px-4 py-3 text-sm text-foreground"
      >
        <CircleAlert class="mt-0.5 size-4 shrink-0 text-destructive" aria-hidden="true" />
        <p class="min-w-0 wrap-break-word">{error}</p>
      </div>
    {/if}

    <!-- Sticky footer -->
    <div class="border-t border-border pb-[env(safe-area-inset-bottom)]">
      {@render footer({ requestClose: handleCloseRequest })}
    </div>
  </div>

  <!-- Discard dialog -->
  {#if showDiscardDialog}
    <div
      class="fixed inset-0 z-[120] flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
    >
      <div
        bind:this={discardElement}
        tabindex="-1"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="drawer-discard-title"
        aria-describedby="drawer-discard-description"
        class="w-full max-w-md rounded-sm border-2 border-destructive bg-card p-6 shadow-xl"
      >
        <h3
          id="drawer-discard-title"
          class="mb-2 font-bebas text-xl tracking-widest text-destructive uppercase"
        >
          {discardTitle ?? m.drawer_discard_title()}
        </h3>
        <p id="drawer-discard-description" class="mb-6 text-sm text-muted-foreground">
          {discardDescription ?? m.drawer_discard_description()}
        </p>
        <div class="flex justify-end gap-3">
          <Button type="button" variant="ghost" onclick={handleDiscardConfirm}>
            {discardConfirm ?? m.drawer_discard_confirm()}
          </Button>
          <Button type="button" variant="default" onclick={handleDiscardCancel}>
            {discardCancel ?? m.drawer_discard_cancel()}
          </Button>
        </div>
      </div>
    </div>
  {/if}
{/if}
