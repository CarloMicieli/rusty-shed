# Track Inventory

Stock and purchases of railway tracks, shown at `/accessories/tracks`.

- An inventory holds track products with the quantity in stock and the quantity required. Pieces
  short of what is required come first.
- Adding, editing or deleting a purchase changes the stock with it. The price is entered per unit
  for a new purchase and as the total when editing one.
- Each product can have one image, added, cropped, replaced or deleted in its details drawer
  (`ProductImage` in `../accessories`). It is exported and imported along with the product.
- `TrackInventoryService` wraps the Tauri commands of
  `src-tauri/src/accessories/interface/railway_tracks`. The root layout puts it in context; components
  read it with `getTrackInventoryContext()`.
- The header with the tabs, the inventory dialogs and the purchase history are shared with scenery
  and live in `../accessories`.
