# Maintenance Feature

The service history of the vehicles in the collection, and when each is due again.

- `MaintenanceState.svelte.ts` holds the list of cards; `MaintenanceDetailState.svelte.ts` holds one card with its services.
- `services/MaintenanceService.ts` calls the backend.
- `utils/` groups the cards by urgency and names the types of service.
- `components/` holds the list, the timeline and the drawers.

`LogMaintenanceDrawer` is opened by the root layout. It logs a service with one command, which creates the card of the vehicle when it is missing and takes the [spare parts](../spare-parts/README.md) used out of stock. Either all of it is saved or nothing is.
