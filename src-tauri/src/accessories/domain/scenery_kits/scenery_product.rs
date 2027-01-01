use super::scenery_category::SceneryCategory;
use super::scenery_id::SceneryId;
use super::scenery_scale::SceneryScale;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::DeliveryDate;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use serde::{Deserialize, Serialize};

/// The texts of a scenery product in one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryTranslation {
    pub lang: Language,
    /// Product name or short description.
    pub description: String,
    /// Extended product information.
    pub details: Option<String>,
}

/// A scenery product or kit as sold by its manufacturer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryProduct {
    pub id: SceneryId,
    pub manufacturer_id: ManufacturerId,
    /// The product code, unique for each manufacturer.
    pub product_code: String,
    /// None when unknown, or when no category fits.
    pub category: Option<SceneryCategory>,
    pub scale: SceneryScale,
    /// Size of the finished item, in millimetres.
    pub length_mm: Option<u32>,
    pub width_mm: Option<u32>,
    pub height_mm: Option<u32>,
    /// When the manufacturer released the product: `YYYY`, `YYYY/MM` or `YYYY/Qn`.
    #[specta(type = Option<String>)]
    pub delivery_date: Option<DeliveryDate>,
    /// At most one entry for each language.
    pub translations: Vec<SceneryTranslation>,
}

/// The attributes of a scenery product a user can edit.
#[derive(Debug, Clone)]
pub struct SceneryProductDetails {
    pub manufacturer_id: ManufacturerId,
    pub product_code: String,
    pub category: Option<SceneryCategory>,
    pub scale: SceneryScale,
    pub length_mm: Option<u32>,
    pub width_mm: Option<u32>,
    pub height_mm: Option<u32>,
    pub delivery_date: Option<DeliveryDate>,
    pub translations: Vec<SceneryTranslation>,
}

impl SceneryProduct {
    /// Creates a product, checking that its details are complete and valid.
    pub fn new(id: SceneryId, details: SceneryProductDetails) -> Result<Self, DomainError> {
        let product_code = details.product_code.trim().to_string();
        if product_code.is_empty() {
            return Err(DomainError::validation_general("Product code is required"));
        }

        let sizes = [details.length_mm, details.width_mm, details.height_mm];
        if sizes
            .into_iter()
            .flatten()
            .any(|size| size == 0 || size > i32::MAX as u32)
        {
            return Err(DomainError::validation_general(
                "Dimensions must be greater than zero",
            ));
        }

        let mut translations: Vec<SceneryTranslation> = Vec::new();
        for translation in details.translations {
            if translations.iter().any(|t| t.lang == translation.lang) {
                return Err(DomainError::validation_general(
                    "Only one translation is allowed for each language",
                ));
            }
            let description = translation.description.trim().to_string();
            if description.is_empty() {
                return Err(DomainError::validation_general(
                    "Every translation needs a description",
                ));
            }
            translations.push(SceneryTranslation {
                lang: translation.lang,
                description,
                details: translation
                    .details
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty()),
            });
        }
        if translations.is_empty() {
            return Err(DomainError::validation_general(
                "A description is required in at least one language",
            ));
        }

        Ok(Self {
            id,
            manufacturer_id: details.manufacturer_id,
            product_code,
            category: details.category,
            scale: details.scale,
            length_mm: details.length_mm,
            width_mm: details.width_mm,
            height_mm: details.height_mm,
            delivery_date: details.delivery_date,
            translations,
        })
    }

    /// The identifier for a manufacturer's product code.
    ///
    /// Different codes may give the same text, and an identifier stays in use
    /// when its product gets another code, so later attempts add a number.
    pub fn id_for(manufacturer_id: &ManufacturerId, product_code: &str, attempt: u32) -> SceneryId {
        let manufacturer = manufacturer_id
            .as_ref()
            .rsplit(':')
            .next()
            .unwrap_or_default();
        let code = match attempt {
            0 => product_code.to_string(),
            _ => format!("{product_code}-{}", attempt + 1),
        };
        // A code of symbols only leaves nothing to build the identifier with
        let id = SceneryId::new_from_parts(&[manufacturer, &code]);
        if id.as_ref().ends_with(':') {
            return SceneryId::new_from_parts(&[manufacturer, "product"]);
        }
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn details() -> SceneryProductDetails {
        SceneryProductDetails {
            manufacturer_id: ManufacturerId::new_from_parts(&["faller"]),
            product_code: " 110 100 ".to_string(),
            category: None,
            scale: SceneryScale::NEUTRAL,
            length_mm: None,
            width_mm: None,
            height_mm: None,
            delivery_date: None,
            translations: vec![text(Language::English, "Station", Some("  "))],
        }
    }

    fn text(lang: Language, description: &str, details: Option<&str>) -> SceneryTranslation {
        SceneryTranslation {
            lang,
            description: description.to_string(),
            details: details.map(str::to_string),
        }
    }

    fn create(details: SceneryProductDetails) -> Result<SceneryProduct, DomainError> {
        let id = SceneryProduct::id_for(&details.manufacturer_id, &details.product_code, 0);
        SceneryProduct::new(id, details)
    }

    #[test]
    fn it_should_trim_texts() {
        let product = create(details()).unwrap();
        assert_eq!(product.id.as_ref(), "trn:scenery:faller:110-100");
        assert_eq!(product.product_code, "110 100");
        assert_eq!(product.translations[0].details, None);
    }

    #[rstest]
    #[case::length(Some(1), None, None)]
    #[case::width(None, Some(1), None)]
    #[case::height(None, None, Some(1))]
    fn it_should_accept_each_dimension_alone(
        #[case] length_mm: Option<u32>,
        #[case] width_mm: Option<u32>,
        #[case] height_mm: Option<u32>,
    ) {
        let product = create(SceneryProductDetails {
            length_mm,
            width_mm,
            height_mm,
            ..details()
        });
        assert!(product.is_ok());
    }

    #[rstest]
    #[case::code(SceneryProductDetails { product_code: " ".into(), ..details() })]
    #[case::zero_size(SceneryProductDetails { width_mm: Some(0), ..details() })]
    #[case::huge_size(SceneryProductDetails { width_mm: Some(u32::MAX), ..details() })]
    #[case::no_text(SceneryProductDetails { translations: vec![], ..details() })]
    #[case::blank_text(SceneryProductDetails {
        translations: vec![text(Language::Italian, " ", Some("Solo dettagli"))], ..details()
    })]
    #[case::same_language(SceneryProductDetails {
        translations: vec![text(Language::French, "A", None), text(Language::French, "B", None)],
        ..details()
    })]
    fn it_should_reject_invalid_details(#[case] details: SceneryProductDetails) {
        assert!(matches!(
            create(details),
            Err(DomainError::ValidationError { .. })
        ));
    }

    #[test]
    fn it_should_give_other_identifiers_on_later_attempts() {
        let faller = ManufacturerId::new_from_parts(&["faller"]);
        let id = |code, attempt| SceneryProduct::id_for(&faller, code, attempt).to_string();
        assert_eq!(id("A 1", 1), "trn:scenery:faller:a-1-2");
        assert_eq!(id("A 1", 2), "trn:scenery:faller:a-1-3");
        assert_eq!(id("***", 0), "trn:scenery:faller:product");
        assert_eq!(id("***", 1), "trn:scenery:faller:2");
    }
}
