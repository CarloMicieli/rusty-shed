# ADR 13: Prototypes and Liveries as Master Data

Status: Accepted

Date: 2026-12-22

Deciders: Project Lead

## 1. Context and Problem Statement

Every rolling stock repeated facts about the real vehicle: company, class, series, type, service level, nickname and a free-text livery. The same livery was spelled in several ways, and none of these texts could be translated without translating them again for every model.

## 2. Decision Drivers

- A text about the real vehicle is written and translated once.
- A single vehicle can still differ: the E.428 226 is the "Pirata", the E.428 is not.
- Colours are named by railway company, so that the same words can mean different liveries.
- Names corrected by the user survive an application update.

## 3. Considered Options

1. **Translate the texts of each rolling stock:** no new concepts, but every translation is repeated for every model.
2. **A translation table for free texts:** translates once, but spellings still drift and a text has no company.
3. **Prototypes and liveries as records the rolling stocks refer to.** (Chosen)

## 4. Decision Outcome

Chosen Option: Option 3

### Rules

- A rolling stock always has a prototype. The company and the category come only from there.
- There is one prototype for each company, class (`series_code`) and sub-series (`variant_code`). The class is not translated; the series label, the nickname and the notes are.
- A livery belongs to one company. A rolling stock can have no livery, or one of the company of its prototype. Different spellings are one livery; real variants are separate ones.
- `type_override`, `service_level_override` and `friendly_name` of a rolling stock are stored only when they differ from the prototype. A service level of the prototype does not apply to a vehicle with its own type.
- The `rolling_stock_details` view resolves overrides and languages. Queries read from it instead of repeating these rules. A missing text falls back to English, then to any other language.
- Records that come with the application, or that are in use, cannot be deleted. The company and category of a prototype in use cannot change.
- The seed adds missing records and never overwrites existing ones.
- Models taken from the online catalogue are matched ignoring case, spaces and punctuation. What does not match is created when the model is saved.

### Consequences

Positive:

- A livery or nickname is corrected and translated in one place, and search finds it in every language.
- Forms ask for one prototype instead of company, class, series and type.

Negative:

- A vehicle of an unknown class needs a prototype first. The forms create it in place.
- Corrections in later seeds do not reach existing installations; they need a migration.
- The archive format changes to version `2.0`, and version `1.0` is refused.

## 5. More Information

- [ADR 9: Localized Data Management](0009-localized-data-management.md)
- [Export and Import Archive Format](../export-import-archive.md)
