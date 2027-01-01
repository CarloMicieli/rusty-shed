# Svelte 5 Page Component Hierarchy

This document provides a structural audit and component mapping for all "Page" components in the project (under `src/routes/`). Each page lists its custom Svelte component hierarchy down to the great-grandchild level, with summaries for each node.

---

## Welcome (`src/routes/+layout.svelte`)

Shown by the root layout in place of the app until the welcome is completed.

### Hierarchy

- **WelcomeWizard**
  - **Location:** src/lib/features/onboarding/WelcomeWizard.svelte
  - **Summary:** The first screen of a new installation, in three steps. Language and theme apply as they are chosen.
  - **Children:**
    - **BasicsStep**  
      _Location:_ src/lib/features/onboarding/steps/BasicsStep.svelte  
      _Summary:_ Language and theme, as **ChoiceGroup** cards.
    - **ModelingStep**  
      _Location:_ src/lib/features/onboarding/steps/ModelingStep.svelte  
      _Summary:_ Favourite scale, power system and units, as **ChoiceGroup** cards.
    - **ImportStep**  
      _Location:_ src/lib/features/onboarding/steps/ImportStep.svelte  
      _Summary:_ Starts with an empty collection, an archive (**ImportWizard**) or a Google Drive backup (**DriveRestore**, only in development).

---

## Dashboard (`src/routes/dashboard/+page.svelte`)

### Hierarchy

- **Dashboard Page**
  - **Location:** src/routes/dashboard/+page.svelte
  - **Summary:** The home page: the value and size of the collection, the budget, the latest arrivals and what needs attention.
  - **Children:**
    - **PageHeader**  
      _Location:_ src/lib/components/PageHeader.svelte  
      _Summary:_ The section, title, description and actions of a page. In small windows only the title and the actions are shown, in the **PageBar** (src/lib/components/PageBar.svelte) of the layout, with the icons of the **HeaderAction**s.
    - **CollectionValue**  
      _Location:_ src/lib/features/dashboard/components/CollectionValue.svelte  
      _Summary:_ What the collection is worth, with a button to hide it.
    - **PreordersCard**  
      _Location:_ src/lib/features/dashboard/components/PreordersCard.svelte  
      _Summary:_ The number of preorders, and when the next one is expected if a date is known.
    - **CollectionStats**  
      _Location:_ src/lib/features/dashboard/components/CollectionStats.svelte  
      _Summary:_ A **StatTile** for each of models, publications, track and scenery.
    - **StatTile**  
      _Location:_ src/lib/features/dashboard/components/StatTile.svelte  
      _Summary:_ A figure with its label, icon and optional note, linking to the page with the items.
    - **BudgetCard**  
      _Location:_ src/lib/features/dashboard/components/BudgetCard.svelte  
      _Summary:_ What is left of the budget of the month, or by how much it is over, linking to Finance. Without a budget it offers to set one.
    - **SpendingChart**  
      _Location:_ src/lib/features/dashboard/components/SpendingChart.svelte  
      _Summary:_ The spending of each month of this year, linking to Finance. Also shown when nothing was spent.
    - **YearlySpendingChart**  
      _Location:_ src/lib/features/dashboard/components/YearlySpendingChart.svelte  
      _Summary:_ The spending of the previous five years, newest first, split into models, accessories, decoders, spare parts and publications. Also shown when nothing was spent.
    - **ChartGrid**  
      _Location:_ src/lib/components/charts/ChartGrid.svelte  
      _Summary:_ Grid lines with optional labels, shared by the two charts. `chartScale` gives it round values.
    - **LatestArrivals**  
      _Location:_ src/lib/features/dashboard/components/LatestArrivals.svelte  
      _Summary:_ The last four models that joined the collection.
    - **AttentionList**  
      _Location:_ src/lib/features/dashboard/components/AttentionList.svelte  
      _Summary:_ Services that are due and preorders about to arrive, three at most.

---

## Error (`src/routes/error/+page.svelte`)

### Hierarchy

- **Error Page**
  - **Location:** src/routes/error/+page.svelte
  - **Summary:** Displays a signal failure/error state.
  - **Children:**
    - **SignalFailureView**  
      _Location:_ src/lib/components/signal-failure/SignalFailureView.svelte  
      _Summary:_ Renders error details and troubleshooting info.

---

## Search (`src/routes/search/+page.svelte`)

### Hierarchy

- **Search Page**
  - **Location:** src/routes/search/+page.svelte
  - **Summary:** Global search interface for models and wishlists. The search bar in the header (`src/lib/features/search/components/SearchBar.svelte`) searches the same way.
  - **Children:**
    - **SearchResultCard**  
      _Location:_ src/lib/features/search/components/SearchResultCard.svelte  
      _Summary:_ Displays a single search result.
    - **SearchEmptyState**  
      _Location:_ src/lib/features/search/components/SearchEmptyState.svelte  
      _Summary:_ Shown when no search results are found.

---

## Finance (`src/routes/finance/+page.svelte`)

### Hierarchy

- **Finance Page**
  - **Location:** src/routes/finance/+page.svelte
  - **Summary:** Shows what is left of the hobby budget this month and this year, with the spending of each month, split into models and accessories. Without a budget, only the spending of the current year. The last six years have a button each, and the older ones with purchases are in a drop-down.
  - **Children:**
    - **BudgetTotalCard**  
      _Summary:_ What is left of, or over, the budget of a month or a year.
    - **MonthTable**  
      _Summary:_ The months of a year, with what was spent, available and left.
    - **SpendingSources**  
      _Summary:_ How much of an amount spent went on models and on accessories. Used by the card, the table and the page.
    - **ExtraBudgetList**  
      _Summary:_ Money added to the budget of single months.
    - **BudgetDrawer**  
      _Summary:_ Sets up or edits the monthly or yearly budget.
    - **ExtraBudgetDrawer**  
      _Summary:_ Adds money to the budget of one month.
    - **EmptyState**  
      _(All above, except EmptyState, are under the budget feature.)_

---

## DCC Management (`src/routes/dcc-management/+page.svelte`)

### Hierarchy

- **DCC Management Page**
  - **Location:** src/routes/dcc-management/+page.svelte
  - **Summary:** Two tabs. Vehicles lists the ones with a DCC address, the digital ones without an address and the ones ready for a decoder, with search; decoders are installed, changed and removed from here. Decoders shows the stock and the purchases.
  - **Children:**
    - **DigitalRosterTable**  
      _Location:_ src/lib/features/dcc-management/components/DigitalRosterTable.svelte  
      _Summary:_ Table of the vehicles, grouped by what is left to set up.
    - **DecoderDrawer**  
      _Location:_ src/lib/features/dcc-management/components/DecoderDrawer.svelte  
      _Summary:_ Drawer for installing a decoder, or changing the decoder and address of a vehicle. Offers the decoders in stock that fit.
    - **DecoderFormDrawer**  
      _Location:_ src/lib/features/dcc-management/components/DecoderFormDrawer.svelte  
      _Summary:_ Drawer for adding a decoder that is not in the list. Opened with **+** from the purchases and from **DecoderDrawer**.
    - **DecoderInventoryTable**  
      _Location:_ src/lib/features/dcc-management/components/DecoderInventoryTable.svelte  
      _Summary:_ Table of the decoders bought: available, installed and total.
    - **PurchaseHistory** (shared with the accessories)
    - **DecoderPurchaseDrawer**  
      _Location:_ src/lib/features/dcc-management/components/DecoderPurchaseDrawer.svelte  
      _Summary:_ Drawer for recording or correcting a purchase of decoders.
    - **EmptyState**

---

## Accessories (`src/routes/accessories/`)

`/accessories` opens the tracks. **AccessoriesHeader** links the two pages as tabs. The header, the
inventory tabs and dialogs, the drawer that adds a product and the purchase history are shared, under
`src/lib/features/accessories/components/`. Without an inventory, the first one is created with the
first product or purchase.

### Hierarchy

- **Railway Tracks Page**
  - **Location:** src/routes/accessories/tracks/+page.svelte
  - **Summary:** Shows one track inventory at a time, with the pieces still to buy first and the purchases below.
  - **Children:**
    - **AccessoriesHeader**
    - **InventoryTabs**  
      _Summary:_ Switches between inventories, when there are several; its menu creates, renames and deletes them.
    - **TrackTable**  
      _Summary:_ The pieces, with how many the user has and needs.
    - **QuantitiesDialog**  
      _Summary:_ Corrects how many pieces the user has and needs.
    - **TrackDetailsDrawer**  
      _Summary:_ A track with its purchases, which opens the forms of its product and quantities.
    - **TrackProductDrawer**  
      _Summary:_ The form to add or edit a track product.
    - **PurchaseHistory**
    - **CreateInventoryDialog**
    - **RenameInventoryDialog**
    - **AddTracksPurchaseDrawer**
    - **AddTrackDrawer**  
      _Summary:_ The shared **AddProductDrawer**: adds pieces to the stock, without a purchase.
- **Scenery Page**
  - **Location:** src/routes/accessories/scenery/+page.svelte
  - **Summary:** Shows one scenery inventory at a time, with a search, filters by group and category, and the purchases below.
  - **Children:**
    - **AccessoriesHeader**, **InventoryTabs**, **FilterBar**, **PurchaseHistory**, **CreateInventoryDialog**, **RenameInventoryDialog**
    - **SceneryTable**  
      _Summary:_ The products, with their category, scale and stock.
    - **SceneryDetailsDrawer**  
      _Summary:_ A product with its purchases.
    - **SceneryProductDrawer**  
      _Summary:_ Creates or edits a product, with its texts in four languages.
    - **SceneryPurchaseDrawer**  
      _Summary:_ Adds or edits a purchase; can open the product drawer on top.
    - **QuantityDialog**  
      _Summary:_ Corrects the stock of a product.
    - **AddSceneryDrawer**  
      _Summary:_ The shared **AddProductDrawer**: adds units to the stock, without a purchase.

---

## Publications (`src/routes/publications/+page.svelte`)

### Hierarchy

- **Publications Page**
  - **Location:** src/routes/publications/+page.svelte
  - **Summary:** Lists books and magazine issues, optionally grouped by magazine.
  - **Children:**
    - **PageHeader**, **EmptyState**, **RenameInventoryDialog**
    - **PublicationFilters**  
      _Summary:_ Search, type, status, sorting and grouping.
    - **PublicationsTable**  
      _Summary:_ The publications, with their cover, number or ISBN and status.
    - **SeriesHeader**  
      _Summary:_ A magazine with its missing issues.
    - **PublicationDetailsDrawer**  
      _Summary:_ A publication with its cover, and the actions that change its status.
    - **PublicationFormDrawer**  
      _Summary:_ Creates or edits a book or an issue; uses **CoverPicker**, **AuthorFields**, **PeriodFields** and **OwnershipFields**.
    - **OwnershipDialog**  
      _Summary:_ Marks a publication as owned, or changes the date and notes of its status.

---

## Prototypes (`src/routes/prototypes/+page.svelte`)

### Hierarchy

- **Prototypes Page**
  - **Location:** src/routes/prototypes/+page.svelte
  - **Summary:** Lists the prototypes and the liveries of the railway companies in two tabs, with search and filters by company, category and subcategory.
  - **Children:**
    - **PageHeader**, **SearchableSelect**, **FilterBar**
    - **LibraryTable**  
      _Summary:_ The prototypes, each with a **SymbolImage**, or the liveries, to edit or delete.
    - **PrototypeFormDrawer**  
      _Summary:_ Creates or edits a prototype, with a **PrototypePreview** of its symbol in the liveries of the company.
    - **LiveryFormDrawer**  
      _Summary:_ Creates or renames a livery.  
      _(The table and the drawers are under the prototypes feature.)_

---

## Train Formations (`src/routes/train-formations/+page.svelte`)

### Hierarchy

- **Train Formations Page**
  - **Location:** src/routes/train-formations/+page.svelte
  - **Summary:** Lists the train formations, with how many of their vehicles the user has.
  - **Children:**
    - **FormationTable**
    - **FormationDrawer**  
      _Summary:_ Creates a formation, or edits its name, category, years and epoch.
    - **DeleteFormationDialog**  
      _(All above are under the train-formations feature.)_

---

## Train Formation Detail (`src/routes/train-formations/[id]/+page.svelte`)

### Hierarchy

- **Train Formation Detail Page**
  - **Location:** src/routes/train-formations/[id]/+page.svelte
  - **Summary:** Shows one train, vehicle by vehicle, with the models assigned to it and its notes.
  - **Children:**
    - **TrainStrip**  
      _Summary:_ A picture of the train, with a **RollingStockSymbol** for each vehicle; the ones without a model are outlines.
    - **VehicleList**  
      _Summary:_ The vehicles in order, to move, assign or remove.
    - **AddVehicleDrawer**  
      _Summary:_ Adds prototypes to the train; **PrototypeForm** creates one that is not listed.
    - **AssignModelDrawer**  
      _Summary:_ Chooses a vehicle that the place accepts from the depot.
    - **FormationDrawer**
    - **DeleteFormationDialog**
    - **RichTextEditor**  
      _(All but RichTextEditor are under the train-formations feature.)_

---

## Maintenance (`src/routes/maintenance/+page.svelte`)

### Hierarchy

- **Maintenance Page**
  - **Location:** src/routes/maintenance/+page.svelte
  - **Summary:** Lists and manages maintenance cards.
  - **Children:**
    - **PageHeader**
    - **MaintenanceCardList**  
      _Location:_ src/lib/features/maintenance/components/MaintenanceCardList.svelte  
      _Summary:_ Groups the vehicles into due, upcoming and without a date.
    - **EmptyMaintenanceState**  
      _Location:_ src/lib/features/maintenance/components/EmptyMaintenanceState.svelte  
      _Summary:_ Shown when no maintenance cards exist.
    - **AddMaintenanceCardModal**  
      _Location:_ src/lib/features/maintenance/components/AddMaintenanceCardModal.svelte  
      _Summary:_ Modal for adding a new maintenance card.

---

## Maintenance Detail (`src/routes/maintenance/[id]/+page.svelte`)

### Hierarchy

- **Maintenance Detail Page**
  - **Location:** src/routes/maintenance/[id]/+page.svelte
  - **Summary:** Shows and edits a specific maintenance card.
  - **Children:**
    - **MaintenanceEventTimeline**  
      _Location:_ src/lib/features/maintenance/components/MaintenanceEventTimeline.svelte  
      _Summary:_ Service history of a vehicle; deleting a service asks first.

Both pages log services through the **LogMaintenanceDrawer** of the root layout. A coupler replacement can say which spare parts it used.

---

## Spare Parts (`src/routes/spare-parts/+page.svelte`)

### Hierarchy

- **Spare Parts Page**
  - **Location:** src/routes/spare-parts/+page.svelte
  - **Summary:** Lists the spare parts with the pieces in stock, with a search by name, code or manufacturer.
  - **Children:**
    - **PageHeader**, **EmptyState**
    - **SpareProductTable**  
      _Summary:_ The products, with their type, package size and stock.
    - **SpareProductDetailsDrawer**  
      _Summary:_ A product with its purchases and the movements of its stock.
    - **SpareProductDrawer**  
      _Summary:_ Creates or edits a product.
    - **SparePurchaseDrawer**  
      _Summary:_ Adds or edits a purchase, showing its total and the pieces it adds; can create a product or a seller.

---

## Settings (`src/routes/settings/+page.svelte`)

### Hierarchy

- **Settings Page**
  - **Location:** src/routes/settings/+page.svelte
  - **Summary:** Four tabs: preferences, library, data (archives and cloud backup), and about.
  - **Children:**
    - **SettingsForm**  
      _Location:_ src/lib/components/SettingsForm.svelte  
      _Summary:_ Language, currency, units, theme, favourite scale and power system.
    - **LibrarySection**  
      _Location:_ src/lib/features/settings/components/library/LibrarySection.svelte  
      _Summary:_ Manufacturers, railway companies and sellers, with search, add, edit and delete. Manufacturers and sellers can also be merged. All of them can be marked as favourites.
    - **ExportArchiveSection**  
      _Location:_ src/lib/features/backup/export/components/ExportArchiveSection.svelte  
      _Summary:_ Exports the collection to an archive, or opens the **ImportDrawer**.
    - **CloudBackupSection**  
      _Location:_ src/lib/features/cloud-backup/components/CloudBackupSection.svelte  
      _Summary:_ Google Drive account, backing up now, and the backups to restore. Shown only in development, until its setup is finished. Holds **ConnectivityIndicator**, **GoogleConnectButton** and **BackupList**, which holds **RestoreConfirmModal**.
    - **AboutSection**  
      _Location:_ src/lib/features/settings/components/AboutSection.svelte  
      _Summary:_ Name, description, version, authors and licence of the app, read from `Cargo.toml` by the backend.

---

## Settings Import (`src/routes/settings/import/+page.svelte`)

### Hierarchy

- **Settings Import Page**
  - **Location:** src/routes/settings/import/+page.svelte
  - **Summary:** Import data into the app.
  - **Children:**
    - **PageHeader**
    - **ImportWizard**  
      _Location:_ src/lib/features/backup/import/components/ImportWizard.svelte  
      _Summary:_ The steps of an import, shared with the **ImportDrawer**: **ImportDropZone**, **ImportPreview**, **ImportReport**. With data in the app, the preview asks whether to merge or replace, and **ReplaceConfirmDialog** asks to type a keyword before replacing.

---

## Depot (`src/routes/depot/+page.svelte`)

### Hierarchy

- **Depot Page**
  - **Location:** src/routes/depot/+page.svelte
  - **Summary:** Lists every vehicle the user has at home, grouped by kind, with search, filters and sorting. Rows open the vehicle in the collection.
  - **Children:**
    - **FilterBar**  
      _Location:_ src/lib/components/filters/FilterBar.svelte  
      _Summary:_ Search, filter menus, badges of the selected filters, and the categories as **FilterChip**s with the result count, in this order. Shared by the collection, the depot, the digital roster, the prototypes and the publications.
    - **DepotTable**
    - **AddCollectionItemDrawer**
    - **EmptyState**  
      _(DepotTable is under the depot feature; the drawer comes from the collection, and the filter bar is shared.)_

---

## Debug (`src/routes/debug/+page.svelte`)

### Hierarchy

- **Debug Page**
  - **Location:** src/routes/debug/+page.svelte
  - **Summary:** Developer view with database totals, a searchable log filtered by level (newest first, copyable) and per-table row counts and sizes. Reached from the sidebar footer, or from More on phones, when the developer mode is on in the settings.
  - **Children:**
    - **DebugSummary**
    - **LogViewer**
    - **DatabaseTablesList**
    - **FilterChip**  
      _(The three debug components are under the debug feature, with `DebugState` holding the data, filters and sort; the level chips come from the collection.)_

---

## Collection Detail (`src/routes/collection/[itemId]/+page.svelte`)

### Hierarchy

- **Collection Item Detail Page**
  - **Location:** src/routes/collection/[itemId]/+page.svelte
  - **Summary:** Shows details for a specific collection item.
  - **Children:**
    - **RailwayModelCard**
      - **ModelGallery** — the image on screen, with the thumbnails of the others below it
    - **CollectionItemSidebar**  
      _(Show model details and sidebar for actions.)_

---

## Collection (`src/routes/collection/+page.svelte`)

### Hierarchy

- **Collection Page**
  - **Location:** src/routes/collection/+page.svelte
  - **Summary:** Dashboard for the user's collection.
  - **Children:**
    - **CollectionDashboard**  
      _Location:_ src/lib/features/collecting/CollectionDashboard.svelte  
      _Summary:_ Search, filters and the choice of the view, above a grid of cards or a table. The headers of the table sort both. A card or a row opens the model.
      - **FilterBar**
      - **CollectionTableView**  
        _(The headers that sort are the shared **SortHeader**, also used by the depot.)_

---

## Wishlist Item Detail (`src/routes/wishlists/[wishlistId]/items/[itemId]/+page.svelte`)

### Hierarchy

- **Wishlist Item Detail Page**
  - **Location:** src/routes/wishlists/[wishlistId]/items/[itemId]/+page.svelte
  - **Summary:** Shows details for a specific wishlist item.
  - **Children:**
    - **RailwayModelCard**
      - **ModelGallery**
    - **WishlistItemSidebar**
    - **PurchaseDialog**  
      _(Show model details, sidebar, and purchase dialog.)_

---

## Wishlists (`src/routes/wishlists/+page.svelte`)

### Hierarchy

- **Wishlists Page**
  - **Location:** src/routes/wishlists/+page.svelte
  - **Summary:** Dashboard for all wishlists.
  - **Children:**
    - **WishlistsDashboard**  
      _Location:_ src/lib/features/wishlists/WishlistsDashboard.svelte  
      _Summary:_ Main dashboard for wishlist overview.

---

**Note:**

- All components are Svelte 5, using Runes and feature-modular structure.
- Tauri 2 backend commands are invoked via `commands` or `@tauri-apps/api` in several pages (e.g., collection, wishlist, settings).
- Standard HTML elements are omitted; only custom Svelte components are mapped.
