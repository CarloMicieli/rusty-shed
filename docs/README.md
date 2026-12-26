# Rusty Shed

Rusty Shed is a local-first model railway collection manager built with Tauri 2,
Rust, Svelte 5, and SQLite. It is organized around the workflows of a collector:
cataloguing railway models, tracking owned rolling stock, planning purchases,
recording maintenance, managing digital addresses and decoder installations,
organizing rolling-stock formations, tracking track and layout inventory,
reviewing budgets, and importing or exporting collection data.

## Current application areas

The main desktop routes currently implemented in the application are:

- **Dashboard** - collection totals, purchase groups, recent activity, and charts.
- **Mixed purchases** - models, decoders, publications, tracks, scenery, and spare
  parts bought together, recorded in one step from the home page.
- **Collection** - model and rolling-stock catalogue, acquisition, condition,
  purchase details, and sale information.
- **Prototypes and liveries** - the real vehicles and the liveries of each railway
  company, which rolling stock and train formations refer to.
- **Depot** - every vehicle the user has at home, grouped by kind. It only reads
  the data of the collection.
- **Search** - global search across the collection.
- **Wish lists** - named wish lists, priorities, moving items, and purchase
  conversion.
- **Maintenance** - maintenance cards, service events, status, and dashboards.
- **DCC management** - decoder stock and purchases, digital rolling stock, DCC
  addresses, and install/remove workflows.
- **Train formations** - formation definitions, categories, prototypes, traction
  assignments, and ordered rolling-stock elements.
- **Accessories** - railway tracks and scenery kits, each with inventories,
  products, quantities, and purchases.
- **Finance** - budget configuration, extra budget entries, spending history,
  and quarterly summaries.
- **Settings** - language, regional values, measurement units, power system,
  theme, and reference library management.
- **Backup** - archive export/import, database backup, cloud backup
  integration, and model image storage.

The feature implementations live under `src/lib/features/`; corresponding Rust
bounded contexts live under `src-tauri/src/`.

## Core data model

The application separates catalogue information from ownership:

- A **Railway Model** describes a purchasable product: manufacturer, scale,
  product code, classification, delivery, specifications, and localized text.
- A **Rolling Stock** entry describes a physical or catalogue unit associated
  with a railway model: identification, railway company, category, epoch,
  technical specifications, couplers, and DCC properties.
- A **Prototype** describes a real vehicle: railway company, class, sub-series,
  category, type, and service level. A **Livery** belongs to a railway company.
  Rolling stock refers to them and stores only what differs.
- A **Collection Item** records ownership and purchase/acquisition information
  for one or more owned rolling-stock units.
- **Maintenance Cards and Events** associate service history and the next
  maintenance state with owned rolling stock.
- **Wish Lists** track future purchases and can contain priorities and
  acquisition information.
- **Track Inventories** organize track products and purchases, quantities, and
  layout stock.
- **Scenery Inventories** organize buildings, kits, and landscape materials with
  their purchases and quantities.
- **Train Formations** group rolling-stock elements into operational consists.

Domain identifiers, measurements, currencies, dates, and value objects are
defined in the Rust domain and cross the IPC boundary through generated Specta
types. SQLite stores the local application data and embedded migrations are
applied automatically.

## Architecture

The backend uses feature-oriented Clean Architecture / Domain-Driven Design:

```text
Interface / Tauri commands
        |
        v
Application / use cases and query handlers
        |
        v
Domain / entities, value objects, repository traits
        |
        v
Infrastructure / SQLx repositories and SQLite mapping
```

Backend modules commonly contain `domain`, `application`, `infrastructure`, and
`interface` directories. State changes go through application use cases and the
Unit of Work; read operations use a CQRS-style query path where appropriate.
Database writes are staged in a transaction and committed only after the use case
succeeds.

The frontend has fewer layers, as the business rules and use cases are in Rust:

```text
Components and pages / Svelte 5
        |
        v
State / classes with runes
        |
        v
Services / the only code that calls Tauri
        |
        v
Generated Specta bindings
```

Pure functions for filtering, sorting and mapping can be used by every layer, and
so can the types of the bindings. Everything above the services is tested without a
running Tauri instance. Some of the existing code doesn't follow this structure yet:
see the [known gaps](frontend-architecture.md#14-known-gaps).

Relevant architecture documents:

- [ADR index](adr/README.md)
- [Feature implementation](feature-implementation.md)
- [Query system](query-system.md)
- [Frontend architecture](frontend-architecture.md)
- [Architecture test safeguards](architecture-tests.md)

## Technical stack

| Area                | Technology                                    |
| ------------------- | --------------------------------------------- |
| Desktop application | Tauri 2                                       |
| Backend             | Rust                                          |
| Persistence         | SQLite and SQLx                               |
| Frontend            | Svelte 5, SvelteKit, Vite                     |
| UI                  | shadcn-svelte, bits-ui, Tailwind CSS 4        |
| Type bridge         | tauri-specta generated bindings               |
| Localization        | Paraglide-JS                                  |
| Frontend tests      | Vitest, Testing Library, WebdriverIO          |
| Backend tests       | Cargo, SQLx test databases, mock repositories |

The Rust type and command contracts are generated with
`pnpm specta:generate`; generated frontend bindings must not be edited manually.
User-facing text is localized through Paraglide and Rust errors are mapped to
localized frontend messages.

## Documentation index

- [Contributing and local setup](../README.md)
- [Architecture decision records](adr/README.md)
- [Backend feature implementation](feature-implementation.md)
- [Backend query system](query-system.md)
- [Frontend architecture](frontend-architecture.md)
- [Architecture tests](architecture-tests.md)
- [Design system](ux/design-system.md)
