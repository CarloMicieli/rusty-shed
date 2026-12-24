//! Finds the prototype that a free text describes, however it is spelled.

use crate::prototypes::domain::classification::RollingStockCategory;
use crate::prototypes::domain::prototype::Prototype;

/// Reduces a text to what matters to compare it: `ALn 668`, `Aln.668` and `aln-668` are the same.
pub fn comparable(text: &str) -> String {
    slug::slugify(text).replace('-', "")
}

/// The language neutral code of a sub-series: `1` for "1a serie", or else the text itself.
pub fn variant_code_of(series: &str) -> String {
    ordinal(series).unwrap_or_else(|| slug::slugify(series).to_uppercase())
}

/// The number in "1a serie", "2ª Serie", "3rd series" and the like.
fn ordinal(series: &str) -> Option<String> {
    let text = comparable(series);
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    let is_ordinal = ["serie", "series"].iter().any(|word| {
        text.strip_suffix(word)
            .and_then(|rest| rest.strip_prefix(&digits))
            .is_some_and(|suffix| suffix.len() <= 3)
    });
    (is_ordinal && !digits.is_empty()).then_some(digits)
}

/// Whether the text only numbers a sub-series, such as "2a serie", without naming a class.
pub fn is_series_number(text: &str) -> bool {
    ordinal(text).is_some()
}

/// Finds the prototype of a vehicle whose class is only known from its road number.
///
/// The longest class counts: `E.444R 071` is an E.444R, not an E.444.
pub fn find_by_road_number<'a>(
    prototypes: &'a [Prototype],
    category: Option<RollingStockCategory>,
    road_number: &str,
    series: Option<&str>,
) -> Option<&'a Prototype> {
    let road_number = slug::slugify(road_number);
    let mut class = String::new();
    let beginnings: Vec<String> = road_number
        .split('-')
        .map(|part| {
            class.push_str(part);
            class.clone()
        })
        .collect();
    let class = beginnings.iter().rev().find(|class| {
        !class.is_empty()
            && prototypes
                .iter()
                .any(|prototype| comparable(&prototype.series_code) == **class)
    })?;
    find_matching(prototypes, category, class, series)
}

/// Finds the prototype with the given class and sub-series among the ones of a company.
///
/// The vehicles of the given category come first, as others may see the category in another
/// way: the trailer of a railcar is a coach for some catalogues.
pub fn find_matching<'a>(
    prototypes: &'a [Prototype],
    category: Option<RollingStockCategory>,
    series_code: &str,
    series: Option<&str>,
) -> Option<&'a Prototype> {
    let series_code = comparable(series_code);
    if series_code.is_empty() {
        return None;
    }
    let series = series.filter(|series| !comparable(series).is_empty());

    let mut candidates: Vec<&Prototype> = prototypes
        .iter()
        .filter(|prototype| comparable(&prototype.series_code) == series_code)
        .filter(|prototype| has_series(prototype, series))
        .collect();
    candidates.sort_by_key(|prototype| Some(prototype.category) != category);
    candidates.first().copied()
}

fn has_series(prototype: &Prototype, series: Option<&str>) -> bool {
    let Some(series) = series else {
        return prototype.variant_code.is_none();
    };
    let Some(variant_code) = &prototype.variant_code else {
        return false;
    };
    let wanted = comparable(series);
    comparable(variant_code) == wanted
        || comparable(variant_code) == comparable(&variant_code_of(series))
        || prototype
            .texts
            .series_label
            .values()
            .any(|label| comparable(label) == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::{Language, LocalizedText};
    use pretty_assertions::assert_eq;

    fn prototypes() -> Vec<Prototype> {
        let mut first = Prototype::for_test("e646-1", RollingStockCategory::Locomotive, "E.646");
        first.variant_code = Some("1".to_string());
        first.texts.series_label = LocalizedText::in_language(Language::Italian, "Prima serie");
        let trailer = Prototype::for_test(
            "le680",
            RollingStockCategory::ElectricMultipleUnit,
            "Le 680",
        );
        let railcar = Prototype::for_test("aln668", RollingStockCategory::Railcar, "ALn 668");
        vec![first, trailer, railcar]
    }

    fn found(category: RollingStockCategory, code: &str, series: Option<&str>) -> Option<String> {
        find_matching(&prototypes(), Some(category), code, series).map(|p| p.series_code.clone())
    }

    #[test]
    fn it_should_ignore_spelling_differences() {
        for code in ["ALn 668", "Aln.668", "aln668"] {
            assert!(
                found(RollingStockCategory::Railcar, code, None).is_some(),
                "{code}"
            );
        }
        assert_eq!(found(RollingStockCategory::Railcar, "ALn 663", None), None);
        assert_eq!(found(RollingStockCategory::Railcar, " - ", None), None);
    }

    #[test]
    fn it_should_find_the_sub_series_by_code_label_and_ordinal() {
        for series in ["1", "prima SERIE", "1a serie", "1ª serie", "1st series"] {
            assert!(
                found(RollingStockCategory::Locomotive, "E 646", Some(series)).is_some(),
                "{series}"
            );
        }
        assert_eq!(
            found(RollingStockCategory::Locomotive, "E 646", Some("2a serie")),
            None
        );
        assert_eq!(found(RollingStockCategory::Locomotive, "E 646", None), None);
    }

    #[test]
    fn it_should_find_the_class_in_the_road_number() {
        let mut prototypes = prototypes();
        for class in ["E.444", "E.444R"] {
            let category = RollingStockCategory::Locomotive;
            prototypes.push(Prototype::for_test(class, category, class));
        }
        let class = |road_number: &str, series: Option<&str>| {
            find_by_road_number(&prototypes, None, road_number, series)
                .map(|prototype| prototype.series_code.as_str())
        };

        assert_eq!(class("E.646 028", Some("1a serie")), Some("E.646"));
        assert_eq!(class("E.646 028", Some("2a serie")), None);
        assert_eq!(class("E.444 005", None), Some("E.444"));
        assert_eq!(class("E.444R 071", None), Some("E.444R"));
        assert_eq!(class("E.4440", None), None);
        assert_eq!(class("23 83 430 7 783-6", None), None);
        assert_eq!(class("", None), None);
    }

    #[test]
    fn it_should_find_a_vehicle_of_another_category() {
        assert!(found(RollingStockCategory::PassengerCar, "Le 680", None).is_some());
    }

    #[test]
    fn it_should_keep_sub_series_codes_language_independent() {
        assert_eq!(variant_code_of("2a serie"), "2");
        assert_eq!(variant_code_of("prototipo"), "PROTOTIPO");
        assert_eq!(variant_code_of("1800"), "1800");
        assert_eq!(variant_code_of("Serie 218"), "SERIE-218");
    }
}
