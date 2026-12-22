# ADR 14: Spare Parts Stock as Movements

Status: Accepted

Date: 2026-12-22

Deciders: Project Lead

## 1. Context and Problem Statement

A collector buys spare parts in packages and uses them one piece at a time. The app must know how many pieces are left, and count what was spent on them, without the stock, the purchases and the maintenance log ever disagreeing.

## 2. Decision Drivers

- The stock can always be explained by what was bought and used.
- A purchase and its expense cannot differ.
- Logging a service and taking its parts out of stock succeed or fail together.
- Couplers are the first type of spare part, not the only one.

## 3. Considered Options

1. **A quantity on the product, updated by each operation:** simple to read, but it can drift and does not say why it changed.
2. **An expense record created with each purchase:** Finance has no such records, and two copies of an amount can diverge.
3. **Stock as the sum of movements, and spending read from the purchases.** (Chosen)

## 4. Decision Outcome

Chosen Option: Option 3

### Rules

- The stock is the sum of `spare_stock_movements`, in pieces. It is not stored anywhere else and never goes below zero.
- A purchase adds packages × pieces per package. It keeps its own copy of the package size, so changing the product does not change the past.
- What was spent is the price of a package × the number of packages. Finance reads it from `spare_purchases` and shows it apart from models and accessories.
- A purchase cannot be moved to another product. Changing or deleting it is refused when its pieces were already used.
- A service uses at most one product, of the type that `MaintenanceType::accepted_spare_part` allows. It is optional.
- Deleting a service returns its pieces to stock. When a vehicle leaves the collection its services are deleted too, but the pieces stay used.
- A product that was bought or used cannot be deleted.
- Spare parts belong to the `maintenance` module.

### Consequences

Positive:

- Every change of the stock has a date and a reason.
- A new type of part needs a value of `SparePartType` and the services that accept it, without a migration.

Negative:

- The stock cannot be corrected by hand. Pieces lost or found need a new kind of movement.
- A service that uses several products cannot be logged as one.

## 5. More Information

- [ADR 7: Persistence Strategy via Domain Events](0007-persistence-strategy-via-domain-events.md)
- [Export and Import Archive Format](../export-import-archive.md)
