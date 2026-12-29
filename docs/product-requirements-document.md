# Product Requirements: Rusty Shed

## 1. Product Purpose

Rusty Shed is a unified digital workspace for railway collectors to manage the lifecycle of their hobby. It moves beyond simple lists to provide **confidence and clarity** through:

- **Centralized Records:** Every model, rolling stock detail, and purchase history in one place.
- **Seamless Transitions:** Moving items from wishlist to ownership while preserving context.
- **Proactive Management:** Integrated maintenance, budgeting, and data backups to prevent lost tasks or data.

---

## 2. User Experience & Interface

### Layout & Adaptability

The system maintains a consistent identity while optimizing for the user's device:

- **Desktop:** Features a persistent left sidebar for rapid navigation between all sections.
- **Mobile:** Prioritizes core tasks via a five-slot bottom bar, tucking secondary features into a "More" panel.
- **Contextual Editing:** Uses cards, side panels, and drawers to allow information entry without losing the user’s current place in the app.

### Product Feel

- **Fast & Direct:** In-place editing with automatic saving.
- **Immersive:** Uses collector-friendly terminology (e.g., "Signal Failure" for errors).
- **Calm:** Background operations (sync/search) run without interrupting active work.

---

## 3. Feature Pillars

### A. Collection & Inventory Management

- **Model Registry:** Add models with full technical data to the collection or wishlist.
- **Visual Browsing:** Use preview cards with thumbnails, badges, and status labels to scan the fleet.
- **DCC Management:** Manage decoders and DCC addresses with filterable operational views.
- **Decoder Stock:** Record decoder purchases and install decoders from the stock, which follows what was bought and what is in the vehicles.
- **Track & Depot:** Track bulk inventory (track pieces, accessories) with required quantities and stock levels.
- **Train Formations:** Create "consists" (train sets) with composition planning and readiness checks.

### B. Acquisition & Finance

- **Wishlist to Owned:** Track desired items with priority/price; convert to "Owned" with a single click.
- **Mixed Purchases:** Record models, decoders, publications, tracks, scenery and spare parts bought together in one step, with one seller and date. All of them are saved, or none.
- **Favourite Sellers:** Favourite sellers come first in every list to choose a seller from, marked with a heart. The user adds and removes them in the settings. A seller also becomes a favourite when a purchase from it is recorded and it has at least 25 purchases, or at least 25% of all of them once there are 10. One that the user removed is never added again automatically.
- **Favourite Manufacturers and Railway Companies:** They come first in every list to choose one from, marked with a heart. Only the user adds and removes them, in the settings.
- **Hobby Budgeting:** Set monthly/yearly limits with rollover tracking and spend visualization. Counts models, accessories, decoders, spare parts and publications.
- **Acquisition History:** Review recent purchases grouped by event (date, seller, and batch notes).
- **Batch Entry:** Record multiple items at once via a single drawer with smart defaults.

### C. Maintenance & Operations

- **Maintenance Tracker:** A dedicated view for upcoming and overdue tasks, ranked by visual urgency.
- **Integrity Rules:** The system prevents duplicate maintenance cards per item to keep schedules clean.
- **Formatted Notes:** Write rich-text notes (bold, italics, lists) for specific model history or repair logs.

### D. Search & Organization

- **Global Search:** A single search bar to find items across both the collection and wishlist.
- **Categorized Browsing:** Filter the "Depot" by category with collapsible technical rows.
- **Purchases in Any Currency:** A purchase keeps the price and currency that were paid. When that is not the preferred currency, it is converted once, on saving, at the exchange rate of the purchase date (or the last one published before it), and every total uses the converted value. Pre-orders are converted when they are received. Without an exchange rate the purchase is not saved. The preferred currency cannot change while there are purchases; those left in another one can be converted in the settings.
- **Localization:** Support for custom currencies, units (scale/power), and multi-language descriptions.

---

## 4. System Intelligence & Media

- **Smart Media:** Upload images via drag-and-drop; includes a built-in cropper to standardize photo framing. A railway model can have several images: the one marked as preferred, or else the first, stands for it in lists and grids. Tracks, scenery products and publications have one image at most.
- **Background Continuity:** Syncing and saving happen in the background with non-blocking status toasts.
- **Proactive Defaults:** The system remembers favorite scales, common sellers, and recent dates to speed up data entry.
- **Error Recovery:** Critical issues trigger a "Signal Failure" view with clear instructions on how to retry or seek support.

---

## 5. Data Privacy & Trust

- **Local First:** Core collection data stays on the user's device by default.
- **Exchange Rates:** Saving a purchase in another currency asks [Frankfurter](https://frankfurter.dev) for a rate, sending only the two currencies and the date. Nothing is asked for purchases in the preferred currency, or to show totals.
- **Cloud Sync:** Optional cloud backup only triggers after explicit account connection.
- **Portability:** Users can export their entire collection (including images) into a single archive for migration or safekeeping.
- **Data Integrity:** The system automatically prevents "orphaned" records (e.g., a maintenance log existing without a model).

---

> **Source Scope:** This specification is derived from technical requirements and architectural decisions (ADRs) to provide a non-technical overview of system behavior.

**Would you like me to create a "Minimum Viable Product" (MVP) checklist based on these reorganized features?**
