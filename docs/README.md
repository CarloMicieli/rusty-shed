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

The frontend follows the same dependency direction in feature modules:

```text
Presentation / Svelte components
        |
        v
Application / state and use cases
        |
        v
Domain / frontend-specific types and rules
        ^
        |
Infrastructure / Tauri/Specta adapters
```

Svelte 5 runes are used for feature state and reactive UI. Tauri IPC calls are
isolated behind feature services and repository/adaptor code. Frontend domain
and application logic is kept testable without a running Tauri instance.

Relevant architecture documents:

- [ADR index](adr/README.md)
- [Feature implementation](feature-implementation.md)
- [Query system](query-system.md)
- [Frontend architecture standards](frontend-architecture.md)
- [Architecture test safeguards](architecture-tests.md)

## Technical stack

| Area                | Technology                                      |
| ------------------- | ----------------------------------------------- |
| Desktop application | Tauri 2                                         |
| Backend             | Rust                                            |
| Persistence         | SQLite and SQLx                                 |
| Frontend            | Svelte 5, SvelteKit, Vite                       |
| UI                  | shadcn-svelte, bits-ui, Tailwind CSS 4          |
| Type bridge         | tauri-specta generated bindings                 |
| Localization        | Paraglide-JS                                    |
| Frontend tests      | Vitest, Testing Library, WebdriverIO/Playwright |
| Backend tests       | Cargo, SQLx test databases, mock repositories   |

The Rust type and command contracts are generated with
`pnpm specta:generate`; generated frontend bindings must not be edited manually.
User-facing text is localized through Paraglide and Rust errors are mapped to
localized frontend messages.

## Documentation index

- [Contributing and local setup](../README.md)
- [Architecture decision records](adr/README.md)
- [Backend feature implementation](feature-implementation.md)
- [Backend query system](query-system.md)
- [Frontend architecture standards](frontend-architecture.md)
- [Architecture tests](architecture-tests.md)
- [Design system](../DESIGN_SYSTEM.md)
