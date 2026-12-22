# Budget Feature

The hobby budget behind the Finance page: a monthly or yearly amount, extra money for single months, and the spending counted from what was bought.

What was spent is the sum of the railway model, track, scenery, decoder and spare part purchases, in the month of their purchase date. Tracks and scenery are the accessories; decoders and spare parts are sources of their own. Each is shown apart from the models but counted against the same budget. Only purchases in the currency of the budget count. The price of an accessory purchase is the total paid, so it is never multiplied by the quantity. The price of a decoder purchase is for each unit and that of a spare part purchase is for one package, so they are multiplied by the number of units or packages.

- `BudgetYearState.svelte.ts` loads one year from the backend and saves changes. It caches nothing, as a purchase or a new budget changes every month after it.
- `utils/budget-year.ts` holds the calculations and the view types.
- `components/` holds the cards, the table, the list and the drawers.
