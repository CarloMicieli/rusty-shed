# Scenery Inventory

Stock and purchases of buildings, kits and landscape materials, shown at `/accessories/scenery`.

- **Scale** is mandatory. Products without one, such as paint, use `NEUTRAL`.
- **Texts** can be given in English, Italian, German and French; at least one description is needed.
  The app shows the selected language, then English, then any other.
- **Delivery date** belongs to the product: a year, a month (`2024/05`) or a quarter (`2024/Q2`).
- **Purchases** change the stock with them. The same product can be bought many times. The price is
  entered per unit for a new purchase and as the total when editing one.
- **Image**: each product can have one, added, cropped, replaced or deleted in its details drawer
  (`ProductImage` in `../accessories`). It is exported and imported along with the product.
- **Search** runs in the backend, on the texts the user sees, the manufacturer and the product code.

`SceneryInventoryService` wraps the Tauri commands of
`src-tauri/src/accessories/interface/scenery_kits`. The root layout puts it in context; components
read it with `getSceneryInventoryContext()`. The forms are validated by
`$lib/schemas/scenery-forms.ts`, whose schemas are built when a form is created so that their
messages follow the language in use. Parts shared with tracks live in `../accessories`.
