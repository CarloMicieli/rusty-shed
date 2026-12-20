# Budget Feature

The hobby budget behind the Finance page: a monthly or yearly amount, extra money for single months, and the spending counted from the purchases in the collection.

- `BudgetYearState.svelte.ts` loads one year from the backend and saves changes. It caches nothing, as a purchase or a new budget changes every month after it.
- `utils/budget-year.ts` holds the calculations and the view types.
- `components/` holds the cards, the table, the list and the drawers.
