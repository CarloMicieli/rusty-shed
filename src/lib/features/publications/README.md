# Publications

Railway books and magazine issues, owned or wanted, shown at `/publications`.

- **Status**: a publication is owned, on the **want list**, or neither. The date and notes belong to
  the status; everything else, cover included, stays the same when it changes.
- **Want list**: kept apart from the model wishlists on purpose. A wishlist holds railway models,
  with priorities and prices; the want list is only a status. The `wishlist` module knows nothing
  about publications.
- **Books** have a title, one or more authors, a publisher and optionally an ISBN and an edition.
  An ISBN-10 is stored as the ISBN-13 of the same book, so either form finds it and is recognised as
  a duplicate. Every edition is a publication of its own.
- **Magazine issues** belong to a magazine, which is created with its first issue and deleted with
  its last one. The period is a month, several months of one year, a quarter or a whole year. The
  number can be any text, and can be used again in another year.
- **Missing issues** are the gaps between the lowest and the highest whole number of a magazine,
  found by the backend. When a number is used in more than one year, each year is looked at by
  itself. A gap opens the form for its first issue, already on the want list.
- **Cover**: one image, chosen in the form of a new publication (`CoverPicker`) and later edited in
  the details drawer (`ProductImage` in `../accessories`). A new publication has no id to store it
  under, so the form keeps the picture until the publication is saved. If only the cover fails, the
  publication stays and the user is told.
- **Archive**: publications are exported and imported with their status and cover.

`PublicationsState` loads the data, runs the commands and holds the filters, which work on the data
already loaded. The root layout puts it in context, so the filters survive navigation; components
read it with `getPublicationsContext()`. The form is validated by
`$lib/schemas/publication-forms.ts`.
