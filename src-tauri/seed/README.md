# Contributing rolling-stock prototypes

This document explains how to add or update railway rolling-stock
prototypes and their translations. Follow these instructions for every
contribution so the seed data remains consistent, importable, and easy
to review in GitHub.

## 1. Identify the railway company

Before adding a prototype, check the railway-company seed CSV in the
`seed` directory.

-   Use the exact `id` of an existing railway company in the
    `railway_company_id` column.
-   Do not invent, abbreviate, or otherwise alter an existing company
    ID.
-   If the company does not exist, add it to the railway-company seed
    data first, following that file's schema and conventions. Then use
    the new ID in the prototype CSV.
-   Keep the company ID identical in every related row.

For example:

``` csv
id,railway_company_id,series_code,variant_code,specification_type,type,service_level,elements_count,is_permanently_coupled,is_motorized,default_is_dummy
trn:prototype:rhb-ge-4-4-iii,trn:railway-company:rhb,Ge 4/4 III,,LOCOMOTIVE,ELECTRIC_LOCOMOTIVE,,,,1,0
```

The example is illustrative: use only enum values and field meanings
supported by the project.

## 2. Add the prototype master-data row

Add one row to the railway prototype master-data CSV. Preserve the exact
header and column order already used by the file:

``` csv
id,railway_company_id,series_code,variant_code,specification_type,type,service_level,elements_count,is_permanently_coupled,is_motorized,default_is_dummy
```

Column guidance:

  ------------------------------------------------------------------------
  Column                              Instructions
  ----------------------------------- ------------------------------------
  `id`                                Unique, stable identifier. Follow
                                      the repository's existing
                                      `trn:prototype:&lt;company&gt;-&lt;series&gt;`
                                      convention.

  `railway_company_id`                Exact railway-company ID from the
                                      railway-company seed CSV.

  `series_code`                       Official or commonly recognized
                                      vehicle series/class designation.

  `variant_code`                      Optional variant designation. Leave
                                      empty when not applicable.

  `specification_type`                Use an existing supported value for
                                      the vehicle's broad specification
                                      category.

  `type`                              Use an existing supported vehicle
                                      type. Do not introduce a new enum
                                      value without updating the
                                      application/schema as required.

  `service_level`                     Fill only when applicable and
                                      supported by the project's
                                      conventions.

  `elements_count`                    Number of vehicles/elements in a
                                      permanently defined unit, where
                                      applicable. Leave empty if not
                                      applicable or not reliably known.

  `is_permanently_coupled`            Boolean value in the format used by
                                      the seed files (normally `0` or
                                      `1`).

  `is_motorized`                      Boolean value in the format used by
                                      the seed files (normally `0` or
                                      `1`).

  `default_is_dummy`                  Boolean value in the format used by
                                      the seed files (normally `0` or
                                      `1`).
  ------------------------------------------------------------------------

### Identifier rules

-   IDs must be unique across the dataset.
-   Use the railway-company slug already established by the repository.
-   Keep IDs stable. Do not change an ID just to improve its display
    name; update the translation instead.
-   Use lowercase, hyphen-separated slugs where that matches existing
    IDs.
-   Do not include individual vehicle numbers when the row represents a
    whole class or series.

## 3. Add translations

Add a matching row to the railway prototype translations CSV. Its
`prototype_id` must exactly match the `id` in the master-data CSV.

Use the existing header and column order:

``` csv
prototype_id,series_label_it,series_label_en,series_label_de,series_label_fr,friendly_name_it,friendly_name_en,friendly_name_de,friendly_name_fr,notes_it,notes_en,notes_de,notes_fr
```

-   `series_label_*`: localized series or class label.
-   `friendly_name_*`: localized familiar name, nickname, or short
    display name, if one exists.
-   `notes_*`: optional localized explanatory notes.
-   Use the language suffix shown in the column name: `it`, `en`, `de`,
    or `fr`.
-   Leave unavailable or inapplicable translations empty. Do not put
    `-`, `null`, `N/A`, or invented translations in empty fields.
-   Keep the translation row's `prototype_id` exactly synchronized with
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
10. Do not add trailing commas to rows.
11. Represent missing values as empty fields between delimiters. For
    example, `series_code,,FREIGHT_CAR` has an empty second field.
12. Use `0` and `1` for boolean fields if that is what the existing seed
    file uses. Do not mix `true`, `false`, `yes`, and `no`.
13. Do not change the header spelling, capitalization, or column order.

### Common CSV mistakes

Incorrect --- a missing field shifts later values into the wrong
columns:

``` csv
trn:prototype:rhb-example,trn:railway-company:rhb,Example,,LOCOMOTIVE,ELECTRIC_LOCOMOTIVE,1,0
```

This row is only correct if it contains exactly the same number of
fields as the header. Check every row rather than relying on visual
alignment.

Incorrect --- semicolons or tabs used as separators:

``` text
id;railway_company_id;series_code
trn:prototype:rhb-example;trn:railway-company:rhb;Example
```

Correct --- comma-delimited CSV with the required full header and one
field per column:

``` csv
id,railway_company_id,series_code,variant_code,specification_type,type,service_level,elements_count,is_permanently_coupled,is_motorized,default_is_dummy
trn:prototype:rhb-example,trn:railway-company:rhb,Example,,,,,,,0,0
```

The example row is illustrative only; populate the correct
classification and flags for the actual vehicle.

## 5. Validate before committing

At minimum, check the following before opening a pull request:

-   [ ] The CSV opens as separate columns in a spreadsheet application.
-   [ ] GitHub recognizes it as a CSV and displays a normal table
    preview.
-   [ ] The file is UTF-8 and comma-delimited.
-   [ ] Every row has exactly the same number of fields as the header.
-   [ ] There are no duplicate prototype IDs.
-   [ ] Every `railway_company_id` exists in the railway-company seed
    CSV.
-   [ ] Every translation `prototype_id` exists in the prototype
    master-data CSV.
-   [ ] There is no more than one translation row for a given
    `prototype_id`.
-   [ ] The master-data and translation files use their exact existing
    headers.
-   [ ] Enum values match values already supported by the project.
-   [ ] Boolean values follow the existing `0`/`1` convention.
-   [ ] Empty values are represented by empty fields, not placeholder
    text.

### Optional validation with Python

Run this from the repository root, adjusting the paths to the actual
seed filenames:

``` python
import csv
from pathlib import Path

master_path = Path("seed/railway_prototypes.csv")
companies_path = Path("seed/railway_companies.csv")
translations_path = Path("seed/railway_prototype_translations.csv")

def read_csv(path):
    # utf-8-sig also detects and removes a BOM if one is present.
    with path.open("r", encoding="utf-8-sig", newline="") as file:
        reader = csv.DictReader(file)
        if reader.fieldnames is None:
            raise ValueError(f"{path}: missing header")
        rows = list(reader)
        expected_columns = len(reader.fieldnames)
        for line_number, row in enumerate(rows, start=2):
            if None in row or any(value is None for value in row.values()):
                raise ValueError(
                    f"{path}:{line_number}: wrong number of columns"
                )
        return reader.fieldnames, rows

company_headers, companies = read_csv(companies_path)
master_headers, prototypes = read_csv(master_path)
translation_headers, translations = read_csv(translations_path)

company_ids = {row["id"] for row in companies}
prototype_ids = [row["id"] for row in prototypes]
prototype_id_set = set(prototype_ids)

assert len(prototype_ids) == len(prototype_id_set), "Duplicate prototype IDs"

for row in prototypes:
    assert row["railway_company_id"] in company_ids, (
        f"Unknown railway company: {row['railway_company_id']}"
    )

translation_ids = [row["prototype_id"] for row in translations]
assert len(translation_ids) == len(set(translation_ids)), (
    "Duplicate translation rows"
)

for prototype_id in translation_ids:
    assert prototype_id in prototype_id_set, (
        f"Translation references unknown prototype: {prototype_id}"
    )

print("CSV structure and references look valid.")
```

Check the actual filenames and headers in your repository before running
the script. If the project has a schema validator or import test, run
that as well; structural CSV validation does not prove that enum values
or business rules are valid.

## 6. Keep the dataset useful and maintainable

-   Prefer one prototype per distinct series or meaningful variant, not
    one row per physical vehicle.
-   Add a separate prototype for a variant only when it has a meaningful
    difference for the application (for example, a distinct
    configuration or vehicle type).
-   Avoid duplicating a class just because it has a different livery.
    Use the rolling-stock livery data for paint schemes.
-   Use official series designations where possible. Put nicknames and
    localized display names in the translation file.
-   Keep historical prototypes when they are relevant to the dataset's
    stated scope, even if they are no longer in regular service. Follow
    the project's agreed historical coverage.
-   Use reliable sources for classifications and names. Add source
    references in the pull request description when helpful.
-   Do not guess technical properties such as motorization, element
    count, or permanent coupling. Leave optional fields empty if the
    information is not known and the schema permits it.

## 7. Pull request checklist

In the pull request description, include:

-   Railway company and vehicle series added or changed.
-   Source references used to verify the information.
-   Whether a railway company was added to the company seed data.
-   Any new enum values or schema changes required (these should be
    coordinated with the application changes).
-   Confirmation that the CSV validation checklist was completed.

A contribution is ready when the master row, translation row, company
reference, and CSV formatting are all consistent.
