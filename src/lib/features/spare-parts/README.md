# Spare Parts Feature

The parts used to maintain the vehicles, such as couplers: what is in stock, what was bought and what was used.

Parts are bought in packages and counted in pieces. The backend calculates the stock from the purchases and the services, so the frontend never changes it directly. See [ADR 14](../../../../docs/adr/0014-spare-parts-stock-as-movements.md).

- `services/SparePartsService.svelte.ts` loads the products and saves products and purchases. A purchase also reloads the budget, as it is part of the spending.
- `utils/spare-parts.ts` says which services use which parts, and turns the errors of the backend into messages.
- `components/` holds the table and the drawers.

Parts are used from the `LogMaintenanceDrawer` of the maintenance feature. A new type of part needs a label and its services in `acceptedSparePart`, matching `MaintenanceType::accepted_spare_part` in the backend.
