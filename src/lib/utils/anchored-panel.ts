import { autoUpdate, computePosition, flip, offset, shift } from '@floating-ui/dom';

export interface PanelPosition {
  x: number;
  y: number;
}

/**
 * Keeps a panel with a fixed position next to the field that opened it: below the field, or above
 * it when there is no room, also while the page scrolls. Stops when the returned function is called.
 */
export function followAnchor(
  anchor: HTMLElement,
  panel: HTMLElement,
  onMove: (position: PanelPosition) => void
): () => void {
  let isCurrent = true;
  const stop = autoUpdate(anchor, panel, async () => {
    // Hidden in a wide window, where it has no height
    const navigation = document.getElementById('bottom-navigation');
    const padding = { top: 8, left: 8, right: 8, bottom: 8 + (navigation?.offsetHeight ?? 0) };
    const { x, y } = await computePosition(anchor, panel, {
      strategy: 'fixed',
      placement: 'bottom-start',
      middleware: [offset(4), flip({ padding }), shift({ padding })]
    });
    if (isCurrent) onMove({ x, y });
  });
  return () => {
    isCurrent = false;
    stop();
  };
}
