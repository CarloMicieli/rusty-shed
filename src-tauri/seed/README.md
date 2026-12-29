# Contributing rolling-stock prototypes

This document explains how to add or update railway rolling-stock
prototypes and their translations. Follow these instructions for every
contribution so the seed data remains consistent, importable, and easy
to review in GitHub.

## 1. Identify the railway company

Before adding a prototype, check the railway-company seed CSV in the
`seed` directory.

- Use the exact `id` of an existing railway company in the
  `railway_company_id` column.
- Do not invent, abbreviate, or otherwise alter an existing company
  ID.
- If the company does not exist, add it to the railway-company seed
  data first, following that file's schema and conventions. Then use
  the new ID in the prototype CSV.
- Keep the company ID identical in every related row.

For example:

```csv
id,railway_company_id,series_code,variant_code,specification_type,type,service_level,elements_count,is_permanently_coupled,is_motorized,default_is_dummy,family_code
trn:prototype:rhb-ge-4-4-iii,trn:railway-company:rhb,Ge 4/4 III,,LOCOMOTIVE,ELECTRIC_LOCOMOTIVE,,,,1,0,
```

The example is illustrative: use only enum values and field meanings
supported by the project.

## 2. Add the prototype master-data row

Add one row to the railway prototype master-data CSV. Preserve the exact
header and column order already used by the file:

```csv
id,railway_company_id,series_code,variant_code,specification_type,type,service_level,elements_count,is_permanently_coupled,is_motorized,default_is_dummy,family_code
```

Column guidance:

---

Column Instructions

---

`id` Unique, stable identifier. Follow
the repository's existing
`trn:prototype:&lt;company&gt;-&lt;series&gt;`
convention.

`railway_company_id` Exact railway-company ID from the
railway-company seed CSV.

`series_code` Official or commonly recognized
vehicle series/class designation.

`variant_code` Optional variant designation. Leave
empty when not applicable.

`specification_type` Use an existing supported value for
the vehicle's broad specification
category.

`type` Use an existing supported vehicle
type. Do not introduce a new enum
value without updating the
application/schema as required.

`service_level` Fill only when applicable and
supported by the project's
conventions.

`elements_count` Number of vehicles/elements in a
permanently defined unit, where
applicable. Leave empty if not
applicable or not reliably known.

`is_permanently_coupled` Boolean value in the format used by
the seed files (normally `0` or
`1`).

`is_motorized` Boolean value in the format used by
the seed files (normally `0` or
`1`).

`default_is_dummy` Boolean value in the format used by
the seed files (normally `0` or
`1`).

`family_code` Optional family of the vehicle, such as
`E.656` for all its series. Leave empty
unless the vehicles really belong
together: see the family rules below.
------------------------------------------------------------------------

### Identifier rules

- IDs must be unique across the dataset.
- Use the railway-company slug already established by the repository.
- Keep IDs stable. Do not change an ID just to improve its display
  name; update the translation instead.
- Use lowercase, hyphen-separated slugs where that matches existing
  IDs.
- Do not include individual vehicle numbers when the row represents a
  whole class or series.

### Family rules

A place in a train formation can accept one prototype or its whole
family. Prototypes of the same company and category with the same
`family_code` can stand in for each other there, so a wrong family lets
the wrong vehicle in.

- Fill in `family_code` only when the vehicles really belong together,
  such as the series of one class. **Similar names don't make a
  family**: E.655 and E.656 are separate, and so are wagons whose names
  differ by a letter.
- When in doubt, leave it empty. The prototype then stands on its own.
- Write the code in exactly the same way in every row of the family.
- A family for a prototype that is already in the seed data needs a
  database migration too. The application only adds missing
  prototypes, and never changes the ones that a user already has.

## 3. Add translations

Add a matching row to the railway prototype translations CSV. Its
`prototype_id` must exactly match the `id` in the master-data CSV.

Use the existing header and column order:

```csv
prototype_id,series_label_it,series_label_en,series_label_de,series_label_fr,friendly_name_it,friendly_name_en,friendly_name_de,friendly_name_fr,notes_it,notes_en,notes_de,notes_fr
```

- `series_label_*`: localized series or class label.
- `friendly_name_*`: localized familiar name, nickname, or short
  display name, if one exists.
- `notes_*`: optional localized explanatory notes.
- Use the language suffix shown in the column name: `it`, `en`, `de`,
  or `fr`.
- Leave unavailable or inapplicable translations empty. Do not put
  `-`, `null`, `N/A`, or invented translations in empty fields.
- Keep the translation row's `prototype_id` exactly synchronized with
  the master row.

A prototype should have a translation row even if only some language
fields are known. This makes the relationship explicit and allows
translations to be completed later.

## 4. CSV validity is mandatory

**Every contribution must be a valid CSV file.** A file that looks
aligned in a text editor but is not valid CSV can fail imports and may
display as a single column or render incorrectly in GitHub's CSV
preview.

Follow these rules:

1.  Keep the header row. Do not add a title, prose, Markdown fences,
    blank preamble, or comments before it.
2.  Keep the same number of columns in every record as in the header.
3.  Use commas as delimiters, consistent with the existing seed files.
4.  Use UTF-8 encoding. Prefer UTF-8 without a byte-order mark (BOM).
5.  Use standard CSV quoting: if a field contains a comma, double quote,
    or line break, enclose the field in double quotes. Escape a quote
    inside a quoted field by doubling it (`""`).
6.  Do not manually align columns with spaces or use tabs as separators.
7.  Do not put Markdown tables or code fences inside a CSV file.
8.  Avoid line breaks inside individual field values. Keep each record
    on one physical line.
9.  Use consistent line endings (LF is recommended).
10. Do not add extra trailing commas to rows. A row without a family
    ends with one comma, as `family_code` is the last column.
11. Represent missing values as empty fields between delimiters. For
    example, `series_code,,FREIGHT_CAR` has an empty second field.
12. Use `0` and `1` for boolean fields if that is what the existing seed
    file uses. Do not mix `true`, `false`, `yes`, and `no`.
13. Do not change the header spelling, capitalization, or column order.

### Common CSV mistakes

Incorrect --- a missing field shifts later values into the wrong
columns:

```csv
trn:prototype:rhb-example,trn:railway-company:rhb,Example,,LOCOMOTIVE,ELECTRIC_LOCOMOTIVE,1,0
```

This row is only correct if it contains exactly the same number of
fields as the header. Check every row rather than relying on visual
alignment.

Incorrect --- semicolons or tabs used as separators:

```text
id;railway_company_id;series_code
trn:prototype:rhb-example;trn:railway-company:rhb;Example
```

Correct --- comma-delimited CSV with the required full header and one
field per column:

```csv
id,railway_company_id,series_code,variant_code,specification_type,type,service_level,elements_count,is_permanently_coupled,is_motorized,default_is_dummy,family_code
trn:prototype:rhb-example,trn:railway-company:rhb,Example,,,,,,,0,0,
```

The example row is illustrative only; populate the correct
classification and flags for the actual vehicle.

## 5. Validate before committing

Run this from the repository root:

```sh
pnpm seed:check
```

It creates an empty database in a temporary folder, never the one of the
application, runs the migrations, imports every file of this folder and
reads the records back. It lists all the problems at once, each with its
file, row and id, for example:

```text
prototypes.csv:12 [trn:prototype:rhb-example] specification_type: `WAGON` is not a category
```

The command checks:

- the header, and the number of columns of every row;
- ids that are repeated, or don't have the right prefix, and records that
  are the same under another id;
- railway companies, manufacturers and prototypes that a row refers to;
- categories, types, service levels, statuses and the other values that
  the application must know;
- numbers, dates and `0`/`1` values;
- the names of a livery, which are needed in all four languages.

It also warns, in one line, about prototypes that have no row of
translations. That is not an error.

To check files that are somewhere else, give their folder. The files that
are not in it are taken from the application:

```sh
pnpm seed:check /path/to/folder
```

CI runs the same command before the tests. The tests have no copy of the
data, so a change in a CSV needs no change in a test. A new column is added
to `SeedFile::columns` in `src-tauri/src/core/infrastructure/seed_files.rs`.

The command can't tell whether the data is true. Check these by hand:

- [ ] `family_code` is filled in only for vehicles that really belong
      together, and is written in the same way in all their rows.
- [ ] GitHub recognizes the file as a CSV and displays a normal table
      preview.
- [ ] Empty values are represented by empty fields, not placeholder
      text.

## 6. Keep the dataset useful and maintainable

- Prefer one prototype per distinct series or meaningful variant, not
  one row per physical vehicle.
- Add a separate prototype for a variant only when it has a meaningful
  difference for the application (for example, a distinct
  configuration or vehicle type).
- Avoid duplicating a class just because it has a different livery.
  Use the rolling-stock livery data for paint schemes.
- Use official series designations where possible. Put nicknames and
  localized display names in the translation file.
- Keep historical prototypes when they are relevant to the dataset's
  stated scope, even if they are no longer in regular service. Follow
  the project's agreed historical coverage.
- Use reliable sources for classifications and names. Add source
  references in the pull request description when helpful.
- Do not guess technical properties such as motorization, element
  count, or permanent coupling. Leave optional fields empty if the
  information is not known and the schema permits it.

## Manufacturer logos

The folder `manufacturer_logos` has the logos of the manufacturers, one
file for each. A manufacturer without a logo is shown by its name only.

To add or replace a logo:

1. Name the file like the last part of the id: `piko.svg` for
   `trn:manufacturer:piko`.
2. Put a single symbol in it, cropped to the logo and with a transparent
   background: no white box, and holes instead of white shapes inside the
   letters. White is only for what is white on a coloured shape.

   ```svg
   <symbol id="logo-piko" viewBox="0 0 1272 288"><path fill="#e3001b" d="…"/></symbol>
   ```

3. Use only shapes and `fill` attributes: no `<style>`, gradients, text,
   images, links or scripts. Aim for less than 15 KB, for example with
   SVGO.
4. Check the logo on a dark and on a light background, as the application
   has both themes. For a colour that is too dark on the dark one, such as
   black or navy, write `fill="var(--logo-ink,#003082)"`: the dark theme
   shows it in white, and the light theme in the colour given.
5. Add a new file to the list in
   `src-tauri/src/core/infrastructure/logos.rs`.
6. Run `pnpm seed:check`.

A changed logo also reaches the databases that already have the
manufacturer, at the next start.

The logos are trademarks of their owners, and only identify the makers of
the models. They were traced from the pictures on two sites:

- the [manufacturer page of modellbahnshop-lippe.com](https://www.modellbahnshop-lippe.com/Fabbricante/Prodotti/it/hersteller.html),
  for the manufacturers that have a company name in `manufacturers.csv`;
- [trenietreni.it](https://www.trenietreni.it/), for the others and for
  `atlas-model-railroad-co`, `atm-antonini`, `black-star`,
  `broadway-limited-imports`, `hag`, `nme`, `oskar` (the emblem only) and
  `tomix`. Many of these pictures are very small, so small text in the logos
  can be unreadable.

The exceptions:

| Logo          | Source                                                   |
| ------------- | -------------------------------------------------------- |
| `athearn`     | The SVG on athearn.com                                   |
| `esu`         | Traced from a picture on esu.eu                          |
| `ree-modeles` | Traced from ree-modeles.com, on an added dark background |

## Railway company logos

The folder `railway_company_logos` has the logos of the railway
companies. The rules for the symbols are the same as above, but the id
starts with `company-logo-`: `company-logo-fs_iv-v` for `fs_iv-v.svg`.

The name of the file says for which models a logo is:

| File          | Used for                                              |
| ------------- | ----------------------------------------------------- |
| `fs.svg`      | The fallback: every epoch that has no logo of its own |
| `fs_vi.svg`   | Epoch VI                                              |
| `fs_iv-v.svg` | Epochs IV and V                                       |

A company with logos for some epochs also needs the fallback, and two
logos can't be for the same epoch. A model of two epochs, such as
`IV/V`, has the logo of the first one. A half epoch counts as the whole,
and a museum model (`Vm`) has the fallback.

A logo that is removed from the folder also disappears from the
databases that have it, at the next start.

The logos are trademarks of their owners, and only identify the companies
of the models. They come from the SVG files of Wikipedia and Wikimedia
Commons, made plain. The changes that can be seen:

| Logo                          | Change                                       |
| ----------------------------- | -------------------------------------------- |
| `br`, `rhb`, `tper`           | The emblem only, without the text next to it |
| `network-rail`, `fnm`, `sncf` | One colour in place of a gradient            |
| `fse`                         | Simplified outlines                          |
| `db-cargo`, `db-cargo-it`     | The logo of DB, which they use               |

The epochs of the logos that have them:

| Company | Logo        | In use                              |
| ------- | ----------- | ----------------------------------- |
| DB      | `db_iii-iv` | Deutsche Bundesbahn, until 1993     |
| FS      | `fs`        | 1965-1982                           |
| FS      | `fs_iv-v`   | 1982-1994, the "logo inclinato"     |
| FS      | `fs_vi`     | Trenitalia                          |
| FSE     | `fse_vi`    | Since the company belongs to the FS |
| RENFE   | `renfe_v`   | From 1988                           |

## 7. Pull request checklist

In the pull request description, include:

- Railway company and vehicle series added or changed.
- Source references used to verify the information.
- Whether a railway company was added to the company seed data.
- Any new enum values or schema changes required (these should be
  coordinated with the application changes).
- Confirmation that `pnpm seed:check` passes.

A contribution is ready when the master row, translation row, company
reference, and CSV formatting are all consistent.
