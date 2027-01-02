# Export and Import Archive Format

Rusty Shed uses a portable archive to export and import collection data and media.
The archive always contains a JSON manifest at its root; media files are optional.

## Supported archive formats

| Operation | Format              | File extension | Notes                                            |
| --------- | ------------------- | -------------- | ------------------------------------------------ |
| Export    | ZIP                 | `.zip`         | Rusty Shed creates this format.                  |
| Import    | ZIP                 | `.zip`         | Standard ZIP archive.                            |
| Import    | Gzip-compressed TAR | `.tar.gz`      | Also accepted when the final extension is `.gz`. |

The import file picker also exposes `.tgz`, but `.tgz` is not a format guaranteed by the archive extractor and should be treated as an interchange alias rather than a canonical extension.

## Archive structure

The manifest must be a root-level entry. Nested wrappers such as `rusty-shed/manifest.json` are not accepted.

```text
package.zip
├── manifest.json
└── images/
    ├── maerklin-37710.png
    └── roco-73234.jpg
```

A TAR archive uses the same relative paths:

```text
package.tar.gz
├── manifest.json
└── images/
    ├── maerklin-37710.png
    └── roco-73234.jpg
```

### `manifest.json`

`manifest.json` is a UTF-8 JSON document containing the exported data and optional package metadata.
It is pretty-printed in archives created by Rusty Shed.

### `images/`

`images/` contains media referenced by the manifest. Each file is stored using only its filename, for example `images/photo.jpg`; nested media directories are not created by the exporter.

The supported image extensions are `.png`, `.jpg`, `.jpeg`, `.webp`, and `.avif`. Manifest image references are bare filenames, without the `images/` folder.

Paths containing `..`, absolute paths, or platform-specific prefixes are rejected. The `manifest.json` entry must be named exactly `manifest.json`.

## Importing over existing data

When the app already has data of the user, the import asks what to do with it. The records that come with the app don't count.

- **Merge** adds the records that are missing. Those that are already there are skipped.
- **Replace** deletes everything first, whatever the archive holds, so that the result is the same as importing the archive into a new installation. The preferences are not touched. The data is first exported to an archive in the `backups` folder of the app data, and the report of the import tells its path: importing that archive with **Replace** brings the data back. When the copy can't be saved, or the import fails, nothing is replaced.

## Manifest schema

The normative manifest definition is the JSON Schema file:

- [src-tauri/schemas/manifest_schema.json](../src-tauri/schemas/manifest_schema.json)

The schema uses JSON Schema Draft 2020-12 and identifies the current format as:

```json
"$id": "https://rusty-shed.app/schemas/manifest/v2.json"
```

### Top-level fields

| Field        | Required | Description                                                   |
| ------------ | -------- | ------------------------------------------------------------- |
| `version`    | Yes      | Manifest format version. The supported value is `"2.0"`.      |
| `data`       | Yes      | Object containing the exported entity arrays.                 |
| `$schema`    | No       | Reference to the manifest JSON Schema.                        |
| `exportedAt` | No       | ISO 8601 date-time when the archive was created.              |
| `source`     | No       | Name and version of the application that created the archive. |

Objects generally reject unknown properties through `additionalProperties: false`. Optional fields must be omitted rather than set to `null`.

Example:

```json
{
  "$schema": "https://rusty-shed.app/schemas/manifest/v2.json",
  "version": "2.0",
  "exportedAt": "2026-11-30T20:38:26.516+01:00",
  "source": "Rusty Shed",
  "data": {
    "manufacturers": [],
    "railwayCompanies": [],
    "railwayModels": [],
    "collectionItems": []
  }
}
```

### `data` entity arrays

`data` is an object of arrays. Every array is optional and defaults to an empty array. The full definitions and required fields are in the linked JSON Schema.

The relevant entity groups are:

- `manufacturers`: manufacturers and their contact/address metadata. `isFavourite` is only there, as `true`, for a favourite. An import adds the favourites of the archive, also to manufacturers that are already there, and never removes one.
- `railwayCompanies`: railway companies and operating periods. `isFavourite` works as for `manufacturers`. `isCustom` is only there, as `true`, for a company that the user added.
- `railwayModels`: catalogue models, including localized descriptions/details and nested rolling-stock records. `images` lists the image files of a model in order, and `image` is the one the user chose to stand for it; without `image`, the first of them does. Versions of the application from before `images` refuse an archive that has it. Optional: archives made before it existed still import, with the image stated by the model or by its collection items.
- `collectionItems`: owned collection records, condition, notes, and purchase/sale information. Their `image` is only in archives made before models had `images`.
- `ownedRollingStocks`: physical rolling-stock instances owned by a collection item.
- `sellers`: shops or private sellers and optional addresses. `isFavourite` is `true` for a favourite and `false` when the user removed the seller from the favourites, so that it isn't added again automatically; without it, nothing was decided yet. On import, a seller that is already in the app takes the value only when nothing was decided there. Versions of the application from before `isFavourite` refuse an archive that has it. Optional: archives made before it existed still import.
- `budget`: the spending limit, with the ones that the years had in `years`, and `extraBudgets`: the amounts added to single months.
- `maintenanceCards` and their nested `events`: service history for collection items.
- `trackProducts` and `trackInventories`: track catalogue products and their images, inventory quantities, and purchases.
- `sceneryProducts` and `sceneryInventories`: scenery products and their images, inventory quantities, and purchases. Every product states its `scale`, with `NEUTRAL` for products that fit every scale. A product can have a `category`, such as `TREES` or `BUSES`. Optional: archives made before it existed still import, but versions of the application from before it refuse an archive that has one, and so do those from before `PAINTS` and `GLUES` with an archive that has one of these two.
- `spareProducts`: spare parts with their `productCode` when it is known, `partType` and `packageSize`, and nested `purchases` and `consumptions`. A purchase has its own `packageSize` and the price of one package. A consumption is a number of pieces, with the `maintenanceEventId` of the service that used them when it still exists. The stock is not in the archive: it is what was bought minus what was used.
- `magazineSeries` and `publications`: magazines with their `publisher`, if it is known, and the books and magazine issues with their cover. A publication can have a `coverPrice`, the list price printed on it, and a `description` in each language, and a book its `publicationYear`. A publication the user owns or wants also has a `status` (`OWNED` or `WANTED`), notes and, when owned, the date it was acquired. An owned publication can have a `purchase` with its price, seller and date. Optional: archives made before it existed still import.
- `prototypes`: the real vehicles, one for each class and sub-series of a railway company, with their type, service level and localized series, nickname and notes. A rolling stock refers to its prototype with `prototypeId`, and states a type, a service level or a nickname only when they differ from the prototype.
- `liveries`: the liveries of each railway company, with a localized name. A rolling stock refers to its livery with `liveryId`.
- `formationCategories` and `trainFormations`: formation categories and composition. An element without an `ownedRollingStockId` has none of the user's own models assigned. `snapshotSeriesCode` and `snapshotCompanyName` are what was noted when a model was assigned: an element that has them without an `ownedRollingStockId` had a model that was deleted. An owned rolling stock has one element at most in each formation: when an archive has more, the first by `positionOrder` keeps it, and the others are imported without it and reported. `matchRule` is `FAMILY` when any vehicle of the family of the prototype is right for the element; without it, only the prototype is. `serviceLevel`, `liveryId`, `roadNumber`, `note` and `evidence` (`DOCUMENTED` or `ASSUMED`) are what is known of the real vehicle: all are optional, and an element whose livery is missing is imported without it and reported. `loads` are the containers on a freight car, each with its `size` (`FEET20`, `FEET30`, `FEET40` or `FEET45`), an optional `livery` as free text, and a `quantity` from 1 to 99; those of an element that isn't a freight car are left out and reported. `origin`, `destination` and `trainNumber` of a formation tell where the real train ran, all optional. Its `sources` have a `title` and optionally a `link` and a `note`; one whose link does not start with `http://` or `https://` is not imported, and reported. Versions of the application from before `matchRule` and these fields refuse an archive that has one of them. Optional: archives made before they existed still import.
- `wishlists` and nested `items`: wishlist names and desired models. The list marked `isDefault` becomes the default on import, unless the app already has a default list. An item has the estimated price as `desiredPrice` and, when any was recorded, the prices asked by sellers as `trackedPrices`, each with its `sellerId`, `price` and `observedOn` date. The sellers they refer to are always included in the archive.
- `decoders`: decoder hardware catalogue records.
- `decoderPurchases`: the decoders bought, with their quantity, price for each unit, seller and date. Exported with the DCC roster. Optional: archives made before it existed still import, and so do those of version 0.6.0 and earlier, whose full export left out `decoders`, `decoderPurchases` and `digitalRollingStocks`. The purchases missing from them have to be entered again.
- `digitalRollingStocks`: DCC roster entries linked to owned rolling stock. Each one has a `dccAddress`: a decoder installed without an address is only in `ownedRollingStocks`. Here and in `ownedRollingStocks`, `decoderFromStock` is `true` when the decoder is one of those in `decoderPurchases`; without it, the decoder does not count as stock.

### Common record rules

- `id` fields are the manifest's unique identifiers and are normally URN-style strings such as `trn:manufacturer:marklin`.
- Cross-record references use `*Id` fields, for example `manufacturerId`, `railwayModelId`, and `collectionItemId`.
- The JSON Schema does not check references. The import checks each one as it saves a record: see [Import behavior](#import-behavior).
- Localized text uses an object with at least one of the keys `en`, `it`, `de` and `fr`:

  ```json
  {
    "description": {
      "en": "Electric locomotive",
      "it": "Locomotiva elettrica"
    }
  }
  ```

- Dates use ISO 8601 date strings (`YYYY-MM-DD`).
- The `deliveryDate` of railway models and scenery products is a year, a month or a quarter: `2024`, `2024/05` or `2024/Q2`.
- The optional `totalLengthMillimeters` of a railway model is the length of the whole set as its maker states it, greater than zero. It can differ from the sum of the lengths of its rolling stocks.
- The `trackType` of a track product can be `CROSSING`. Versions of the application from before this type refuse an archive that has one.
- The optional `length` and `radius` of a track product are millimeters greater than zero, with decimals if needed: `111.06`. Versions of the application from before decimals were kept refuse an archive with any. Zero and negative numbers, which those versions could export, are left out by the import.
- The optional `scale` and `powerMethod` of a track product have the same values as those of a railway model. Archives made before they existed still import, but versions of the application from before them refuse an archive that has one.
- Date-time values use ISO 8601 date-time strings.
- Money values contain an integer `amount` and an ISO-style `currency` code:

  ```json
  {
    "amount": 34999,
    "currency": "EUR"
  }
  ```

  The integer amount is treated as the minor currency unit, as used by the exporter.

- A purchase paid in another currency than the preferred one can have a `conversion`, whatever its kind. The price stays what was paid, and `value` is what the whole purchase is worth, including its quantity:

  ```json
  {
    "value": { "amount": 8612, "currency": "EUR" },
    "rate": "0.8612",
    "rateDate": "2026-01-16",
    "provider": "FRANKFURTER"
  }
  ```

  `rate` is the value of one unit of the currency paid, as text to keep it exact. `rateDate` can come before the purchase, as no rates are published on some days. Optional: archives made before it existed still import, but versions of the application from before it refuse an archive that has one. Importing never downloads a rate: purchases that are not in the preferred currency are left out of the totals until they are converted in the settings.

- Railway-model categories, power methods, conditions, purchase types, priorities, statuses, and other enum fields are constrained by the JSON Schema.
- `ownedRollingStockId` and `rollingStockId` relationships must point to the corresponding manifest records. Formation elements always refer to a prototype, and to an owned rolling stock only when one is assigned.

## Export behavior

The exporter:

1. Builds `manifest.json` from the selected entity groups.
2. Removes null-valued JSON fields.
3. Collects `.png`, `.jpg`, `.jpeg`, `.webp`, and `.avif` media files.
4. Stores media directly below `images/`.
5. Creates a ZIP archive at the requested output path.

The export selection can include railway models, collection items, sellers, maintenance logs, DCC roster data, track inventory, scenery inventory, spare parts, publications, train formations, wishlists, the budget, and orphaned-image handling. Automatically included records may be added when needed to keep references complete.

## Import behavior

The importer:

1. Detects the archive format from the filename.
2. Extracts `manifest.json` from the archive root.
3. Parses the manifest as JSON.
4. Validates it against the embedded copy of `manifest_schema.json`.
5. Saves the records, and reports those that refer to something missing.
6. Reports missing or invalid media as import warnings or failures, according to the operation.
7. Imports media into the application media directory.

Records that are already present are skipped. This includes the decoder and the address of a vehicle: one removed after the export is not put back. Manufacturers and railway companies are recognised by id or by name (ignoring case), formation categories by id or by exact name, railway models by id or by manufacturer, product code, category and rolling stocks, collection items by id or by model and added date, counting the copies, and wishlists by id or by exact name. A budget already present is kept. When a record already present has another id in this installation, the imported records that refer to it are linked to the local one.

The vehicles of a collection item that is already present under another id are matched with the local ones by rolling stock, each once, and the places in the formations, the DCC roster entries and the maintenance cards of the archive refer to those. Among copies of the same model added on the same day, one that was sold, removed or is yet to arrive is matched with one in the same state when possible. The local item and its vehicles don't change:

- A vehicle without a counterpart is skipped and reported, and so are its roster entry and its maintenance card. Its place in a formation is imported empty, and reported.
- A roster entry with another address or decoder than the local vehicle is skipped and reported.
- A maintenance card is added when the local vehicle has none. Otherwise it is skipped and reported. A card without `ownedRollingStockId` goes to the vehicle of its item when there is only one.

A wishlist that is already present keeps its data, and gains the items that are missing. An item is already present when one has the same id, in any list, or the same model in that list, counting the copies. It keeps its data and its list, and gains the tracked prices that are missing.

A track or scenery inventory that is already present, by id, keeps its data, and gains the products and purchases that are missing. A product that is new to the inventory takes the quantity of the archive and, for tracks, the required quantity. The stock of a product that is already there grows only by the purchases that are added: a quantity changed by hand can't be told from an old one, so the local one stays. This also goes for a product that was used up and has only its purchases left. Inventories with the same name but another id stay separate.

The images of a railway model are imported only when it has none here, whether the model is new or already present. They get new names in this installation.

A track product that is already present gains the `scale` and the `powerMethod` that it doesn't have here, and the `details` in each language that has none. A value or a text is never replaced.

The image of a track or scenery product that is already present is imported only when that product has no image yet; an existing image is never replaced. Images are stored under the id the product has in this installation.

A spare product is already present when one has the same id, or the same manufacturer and name. It keeps its data, and gains the purchases and consumptions that are missing. A consumption is left out, and reported, when it needs more pieces than there are. When its service is not in this installation, it is left out of a product that was already present, as its pieces may have been returned, and imported without the service for a new product.

A publication is already present when one has the same id, the same ISBN, or the same magazine, issue number and year. Magazines are matched by name, so imported issues join the magazine that is already there. The status and purchase of a publication that is already present are never changed, and its cover is imported only when it has none.

Schema validation guarantees structural correctness, not that the records an entry refers to exist. A missing reference never refuses the whole archive: the record is skipped, or imported without a link that is not essential, and the report tells which.

### Prototypes and liveries

A prototype can have a `familyCode`, such as `E.656` for each series of that class. Optional: archives made before it existed still import, but versions of the application from before it refuse an archive that has one.

The prototypes and liveries used by the exported models are always included in the archive. A prototype that is already present, by id or by company, class, sub-series and category, and a livery that is already present, by id or by company and code, is skipped and never changed. Changes made to the ones that come with the application, such as a corrected translation, are therefore not carried into an installation that already has them.

### Older archives

Archives with version `1.0` repeated the company, the class and the livery in every rolling stock. They cannot be imported: the import stops with a message that says so.

### Texts

Descriptions and details are exported and imported only in the languages they were written in. No language is filled in from another one or from the product code.

### Models that share a product code

- The same model listed more than once in the archive is imported once. Every collection item and purchase that refers to any of its entries is kept.
- Different models with the same manufacturer and product code are all imported, since the code of one of them is probably wrong.

Both cases are listed as warnings before and after the import.

### Records left out

A record that cannot be saved does not stop the import. The report lists each one with the reason: a missing reference, a value that is not allowed, a missing value, or a conflict with another record. A link to something missing that is not essential, such as an installed decoder, is removed and reported while the record itself is imported.
