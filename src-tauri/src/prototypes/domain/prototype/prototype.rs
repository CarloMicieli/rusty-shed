use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::LocalizedText;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::prototype::PrototypeId;
use serde::{Deserialize, Serialize};

/// A real vehicle: a class of a railway company, like the E.656, or a sub-series of it.
///
/// Rolling stocks and formation elements refer to it instead of repeating its data. The type
/// and the service level are the usual ones, and a rolling stock may differ from them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype {
    pub id: PrototypeId,
    pub railway_company_id: RailwayCompanyId,
    pub category: RollingStockCategory,
    /// The class, e.g. `E.646`. It is the same in every language.
    pub series_code: String,
    /// The sub-series, in a language neutral form, e.g. `1` or `PROTO`.
    pub variant_code: Option<String>,
    /// The name of the family, e.g. `E.656` for each series of it. It is the same in every
    /// language, and stands for one family in each company and category.
    pub family_code: Option<String>,
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
    /// Number of vehicles of a multiple unit.
    pub elements_count: Option<i64>,
    pub is_permanently_coupled: Option<bool>,
    pub is_motorized: bool,
    pub default_is_dummy: bool,
    /// `false` for the prototypes the application comes with.
    pub is_custom: bool,
    pub texts: PrototypeTexts,
}

/// The texts of a prototype that depend on the language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default, rename_all = "camelCase")]
pub struct PrototypeTexts {
    /// The name of the sub-series, e.g. "First series".
    pub series_label: LocalizedText,
    /// The nickname of the class, e.g. "Caimano".
    pub friendly_name: LocalizedText,
    pub notes: LocalizedText,
}

impl Prototype {
    /// Builds the identifier out of company, class and sub-series.
    pub fn id_for(
        railway_company_id: &RailwayCompanyId,
        series_code: &str,
        variant_code: Option<&str>,
    ) -> PrototypeId {
        let company = railway_company_id.slug();
        let name = match variant_code {
            Some(variant) => format!("{company} {series_code} {variant}"),
            None => format!("{company} {series_code}"),
        };
        PrototypeId::new_from_parts(&[name.as_str()])
    }

    /// Checks the invariants, after cleaning up the texts.
    pub fn validated(mut self) -> Result<Self, DomainError> {
        self.series_code = self.series_code.trim().to_string();
        if self.series_code.is_empty() {
            return Err(DomainError::validation("series_code must not be empty"));
        }
        self.variant_code = self
            .variant_code
            .map(|code| code.trim().to_string())
            .filter(|code| !code.is_empty());
        self.family_code = self
            .family_code
            .map(|code| code.trim().to_string())
            .filter(|code| !code.is_empty());
        if let Some(value) = self.rolling_stock_type
            && value.category() != self.category
        {
            return Err(DomainError::validation(format!(
                "'{value}' is not a type of {}",
                self.category
            )));
        }
        if self.elements_count.is_some_and(|count| count < 1) {
            return Err(DomainError::validation("elements_count must be positive"));
        }
        self.texts = PrototypeTexts {
            series_label: self.texts.series_label.trimmed(),
            friendly_name: self.texts.friendly_name.trimmed(),
            notes: self.texts.notes.trimmed(),
        };
        Ok(self)
    }

    /// The family it belongs to, if any.
    pub fn family(&self) -> Option<PrototypeFamily> {
        self.family_code
            .as_deref()
            .map(|code| PrototypeFamily::new(&self.railway_company_id, self.category, code))
    }

    /// Whether both belong to one family. Without one, a prototype has nothing in common with
    /// any other.
    pub fn is_same_family(&self, other: &Self) -> bool {
        self.family().is_some() && self.family() == other.family()
    }

    /// Takes the spelling that the family has in the other prototypes, so that it has only one.
    pub fn with_known_family(mut self, others: &[Prototype]) -> Self {
        let known = others
            .iter()
            .find(|other| other.id != self.id && self.is_same_family(other))
            .and_then(|other| other.family_code.clone());
        self.family_code = known.or(self.family_code);
        self
    }
}

/// A family of prototypes, such as the series of a class.
///
/// The name counts only within a company and a category. Only the case of its letters may differ:
/// similar names, such as those of freight wagons, are different families.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrototypeFamily {
    railway_company_id: RailwayCompanyId,
    category: RollingStockCategory,
    code: String,
}

impl PrototypeFamily {
    pub fn new(
        railway_company_id: &RailwayCompanyId,
        category: RollingStockCategory,
        code: &str,
    ) -> Self {
        Self {
            railway_company_id: railway_company_id.clone(),
            category,
            code: code.to_lowercase(),
        }
    }
}

/// Gives a prototype an identifier that no other one of its company has.
///
/// Different names may have the same identifier, as `ALn 668.1` and `ALn 6681`.
pub fn free_id(prototype: &Prototype, others: &[Prototype]) -> PrototypeId {
    let id = |variant: Option<&str>| {
        Prototype::id_for(
            &prototype.railway_company_id,
            &prototype.series_code,
            variant,
        )
    };
    let variant = prototype.variant_code.as_deref();
    let mut free = id(variant);
    let mut attempt = 2;
    while others.iter().any(|other| other.id == free) {
        let suffix = match variant {
            Some(variant) => format!("{variant} {attempt}"),
            None => attempt.to_string(),
        };
        free = id(Some(&suffix));
        attempt += 1;
    }
    free
}

/// A prototype to use in tests.
#[cfg(test)]
impl Prototype {
    pub fn for_test(id: &str, category: RollingStockCategory, series_code: &str) -> Self {
        Self {
            id: PrototypeId::new_from_parts(&[id]),
            railway_company_id: RailwayCompanyId::new_from_parts(&["fs"]),
            category,
            series_code: series_code.to_string(),
            variant_code: None,
            family_code: None,
            rolling_stock_type: None,
            service_level: None,
            elements_count: None,
            is_permanently_coupled: None,
            is_motorized: false,
            default_is_dummy: false,
            is_custom: false,
            texts: PrototypeTexts::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prototypes::domain::classification::LocomotiveType;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_derive_the_identifier_from_company_class_and_sub_series() {
        let fs = RailwayCompanyId::new_from_parts(&["fs"]);
        assert_eq!(
            Prototype::id_for(&fs, "E.646", Some("1")).as_ref(),
            "trn:prototype:fs-e646-1"
        );
        assert_eq!(
            Prototype::id_for(&fs, "Tipo 1959", None).as_ref(),
            "trn:prototype:fs-tipo-1959"
        );
    }

    #[test]
    fn it_should_refuse_a_type_of_another_category() {
        let mut prototype = Prototype::for_test("x", RollingStockCategory::Railcar, "ALn 668");
        prototype.rolling_stock_type = Some(RollingStockType::Locomotive(
            LocomotiveType::DieselLocomotive,
        ));
        assert!(prototype.validated().is_err());
    }

    #[test]
    fn it_should_refuse_a_blank_class_and_drop_a_blank_sub_series() {
        assert!(
            Prototype::for_test("x", RollingStockCategory::Railcar, "  ")
                .validated()
                .is_err()
        );
        let mut prototype = Prototype::for_test("x", RollingStockCategory::Railcar, " ALn 668 ");
        prototype.variant_code = Some(" ".to_string());
        let prototype = prototype.validated().expect("valid");
        assert_eq!(prototype.series_code, "ALn 668");
        assert_eq!(prototype.variant_code, None);
    }

    fn in_family(id: &str, family: &str) -> Prototype {
        Prototype {
            family_code: Some(family.to_string()),
            ..Prototype::for_test(id, RollingStockCategory::Locomotive, "E.656")
        }
    }

    #[test]
    fn it_should_compare_families_by_name() {
        let first = in_family("fs-e656-1", "E.656");
        assert!(first.is_same_family(&in_family("fs-e656-6", "e.656")));
        for other in ["E.655", "E656", "E.656R"] {
            assert!(!first.is_same_family(&in_family("fs-other", other)));
        }
        assert!(!first.is_same_family(&Prototype {
            railway_company_id: RailwayCompanyId::new_from_parts(&["db"]),
            ..first.clone()
        }));
        assert!(!first.is_same_family(&Prototype {
            category: RollingStockCategory::Railcar,
            ..first.clone()
        }));

        let without = Prototype {
            family_code: None,
            ..first.clone()
        };
        assert!(!without.is_same_family(&first));
        assert!(!without.is_same_family(&without));
    }

    #[test]
    fn it_should_spell_a_family_as_the_other_prototypes_do() {
        let others = [in_family("fs-e656-1", "E.656")];
        let family = |spelled: &str| {
            in_family("fs-e656-6", spelled)
                .with_known_family(&others)
                .family_code
        };
        assert_eq!(family("e.656"), Some("E.656".to_string()));
        assert_eq!(family("E.655"), Some("E.655".to_string()));
    }

    #[test]
    fn it_should_drop_a_blank_family() {
        let family = |code: &str| {
            in_family("fs-e656", code)
                .validated()
                .map(|prototype| prototype.family_code)
        };
        assert_eq!(family("  ").expect("valid"), None);
        assert_eq!(family(" E.656 ").expect("valid"), Some("E.656".to_string()));
    }

    #[test]
    fn it_should_keep_identifiers_from_clashing() {
        let e656 = Prototype::for_test("fs-e656", RollingStockCategory::Locomotive, "E.656");
        let known = Prototype {
            id: PrototypeId::new_from_parts(&["fs e656"]),
            ..e656.clone()
        };
        let mut other = e656;
        other.series_code = "E656".to_string();
        assert_eq!(free_id(&other, &[]).as_ref(), "trn:prototype:fs-e656");
        assert_eq!(
            free_id(&other, &[known]).as_ref(),
            "trn:prototype:fs-e656-2"
        );
    }
}
