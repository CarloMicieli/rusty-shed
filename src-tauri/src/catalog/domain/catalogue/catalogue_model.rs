use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, DeliveryDate, Epoch, PowerMethod, ProductCode,
    RollingStockDetails,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::{Language, LocalizedText};
use crate::prototypes::domain::classification::RollingStockCategory;

/// A railway model as described by the online catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueModel {
    pub manufacturer_id: ManufacturerId,
    pub product_code: ProductCode,
    pub description: CatalogueText,
    pub details: Option<CatalogueText>,
    pub scale: Scale,
    pub epoch: Epoch,
    pub category: Category,
    pub power_method: PowerMethod,
    pub delivery_date: Option<DeliveryDate>,
    pub availability_status: Option<AvailabilityStatus>,
    /// The companies the rolling stocks refer to.
    pub railway_companies: Vec<CatalogueCompany>,
    pub rolling_stocks: Vec<CatalogueRollingStock>,
}

/// A railway company, as named by the catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueCompany {
    pub id: RailwayCompanyId,
    pub name: String,
}

/// A rolling stock of a [`CatalogueModel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueRollingStock {
    pub railway_company_id: RailwayCompanyId,
    /// The class, such as `E.656`; empty when the catalogue does not tell.
    pub series_code: String,
    pub road_number: Option<String>,
    /// `None` when the catalogue does not tell, as for some train sets.
    pub category: Option<RollingStockCategory>,
    /// The type within the category, such as `STEAM_LOCOMOTIVE`.
    pub subcategory: Option<String>,
    pub details: RollingStockDetails,
}

/// A text the catalogue holds in at least one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueText {
    english: Option<String>,
    italian: Option<String>,
}

impl CatalogueText {
    /// Creates a text, or `None` when it is blank in every language.
    ///
    /// Line breaks and repeated spaces are collapsed.
    pub fn new(english: Option<&str>, italian: Option<&str>) -> Option<Self> {
        let clean = |text: Option<&str>| {
            text.map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|text| !text.is_empty())
        };
        let (english, italian) = (clean(english), clean(italian));

        (english.is_some() || italian.is_some()).then_some(Self { english, italian })
    }

    /// Returns the text in the given language, or else in one that is available.
    pub fn in_language(&self, language: Language) -> &str {
        let (first, second) = match language {
            Language::Italian => (&self.italian, &self.english),
            _ => (&self.english, &self.italian),
        };
        first.as_deref().or(second.as_deref()).unwrap_or_default()
    }
}

impl From<CatalogueText> for LocalizedText {
    fn from(text: CatalogueText) -> Self {
        Self {
            en: text.english,
            it: text.italian,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_prefer_the_text_in_the_requested_language() {
        let text = CatalogueText::new(Some("Car"), Some("Carrozza")).expect("text");

        assert_eq!(text.in_language(Language::Italian), "Carrozza");
        assert_eq!(text.in_language(Language::English), "Car");
        assert_eq!(text.in_language(Language::German), "Car");
    }

    #[test]
    fn it_should_fall_back_to_the_available_language() {
        let text = CatalogueText::new(None, Some("Set di \n due  carrozze\n")).expect("text");

        assert_eq!(text.in_language(Language::French), "Set di due carrozze");
    }

    #[test]
    fn it_should_treat_blank_text_as_none() {
        assert_eq!(CatalogueText::new(Some(" \n"), None), None);
    }
}
