# Track Inventory

Stock and purchases of railway tracks, shown at `/accessories/tracks`.

- An inventory holds track products with the quantity in stock and the quantity required. Pieces
  short of what is required come first.
- Adding, editing or deleting a purchase changes the stock with it. The price is entered per unit
  for a new purchase and as the total when editing one.
- `TrackInventoryService` wraps the Tauri commands. The root layout puts it in context; components
  read it with `getTrackInventoryContext()`.
- The header with the tabs, the inventory dialogs and the purchase history are shared with scenery
  and live in `../accessories`.
