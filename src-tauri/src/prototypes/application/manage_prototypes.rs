use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::prototypes::domain::classification::{RollingStockCategory, ServiceLevel, parse_type};
use crate::prototypes::domain::prototype::{
    Prototype, PrototypeId, PrototypeTexts, PrototypeUowExt, PrototypeView, free_id,
    variant_code_of,
};

/// The data of a prototype, to create or to replace one.
#[derive(Debug, Clone)]
pub struct PrototypeInput {
    pub railway_company_id: RailwayCompanyId,
    pub category: RollingStockCategory,
    pub series_code: String,
    /// The code of the sub-series; when missing, it comes from its name.
    pub variant_code: Option<String>,
    pub family_code: Option<String>,
    pub rolling_stock_type: Option<String>,
    pub service_level: Option<ServiceLevel>,
    pub elements_count: Option<i64>,
    pub is_permanently_coupled: Option<bool>,
    pub is_motorized: bool,
    pub default_is_dummy: bool,
    pub texts: PrototypeTexts,
}

impl PrototypeInput {
    /// Builds a prototype of the user, with an identifier that others may have already.
    fn into_prototype(self) -> Result<Prototype, DomainError> {
        let company = RailwayCompanyId::try_from(self.railway_company_id.as_ref())
            .map_err(|error| DomainError::validation(error.to_string()))?;
        if self.service_level.is_some() && !self.category.has_service_level() {
            return Err(DomainError::validation(format!(
                "A {} has no service level",
                self.category
            )));
        }
        let mut prototype = Prototype {
            id: Prototype::id_for(&company, &self.series_code, None),
            railway_company_id: company,
            category: self.category,
            series_code: self.series_code,
            variant_code: self.variant_code,
            family_code: self.family_code,
            rolling_stock_type: parse_type(self.category, self.rolling_stock_type.as_deref())?,
            service_level: self.service_level,
            elements_count: self.elements_count,
            is_permanently_coupled: self.is_permanently_coupled,
            is_motorized: self.is_motorized,
            default_is_dummy: self.default_is_dummy,
            is_custom: true,
            texts: self.texts,
        }
        .validated()?;
        if prototype.variant_code.is_none() {
            prototype.variant_code = prototype
                .texts
                .series_label
                .resolve(Language::Italian)
                .map(variant_code_of);
        }
        Ok(prototype)
    }
}

/// Use case that lists every prototype.
pub struct GetPrototypes;

impl GetPrototypes {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: PrototypeUowExt + Send>(
        unit_of_work: &mut U,
        lang: Language,
    ) -> Result<Vec<PrototypeView>, DomainError> {
        unit_of_work.prototype_repository().find_views(lang).await
    }
}

/// Use case that adds a prototype of the user.
pub struct CreatePrototype;

impl CreatePrototype {
    /// Fails with [`DomainError::Conflict`] when the company has the class and sub-series already.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: PrototypeUowExt + Send>(
        unit_of_work: &mut U,
        input: PrototypeInput,
    ) -> Result<PrototypeId, DomainError> {
        let mut prototype = input.into_prototype()?;
        let mut repository = unit_of_work.prototype_repository();
        let others = repository
            .find_by_company(&prototype.railway_company_id)
            .await?;
        prototype.id = free_id(&prototype, &others);
        let prototype = prototype.with_known_family(&others);
        repository.insert(&prototype).await?;
        Ok(prototype.id)
    }
}

/// Use case that replaces the data of a prototype.
///
/// Company and category cannot change as long as the prototype is in use: the liveries and the
/// types of its rolling stocks depend on them. A new spelling of the family is for all of it.
pub struct UpdatePrototype;

impl UpdatePrototype {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: PrototypeUowExt + Send>(
        unit_of_work: &mut U,
        id: &PrototypeId,
        input: PrototypeInput,
    ) -> Result<(), DomainError> {
        let mut prototype = input.into_prototype()?;
        let mut repository = unit_of_work.prototype_repository();
        let current = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Prototype", id.to_string()))?;

        if (current.railway_company_id != prototype.railway_company_id
            || current.category != prototype.category)
            && repository.find_usage_count(id).await? > 0
        {
            return Err(DomainError::business_rule(
                RefusalReason::PrototypeLocked,
                "Railway company and category of a prototype in use cannot change",
            ));
        }
        prototype.id = current.id.clone();
        prototype.is_custom = current.is_custom;

        let others = repository
            .find_by_company(&prototype.railway_company_id)
            .await?;
        if let Some(family_code) = &prototype.family_code
            && prototype.is_same_family(&current)
        {
            let respelled: Vec<_> = others
                .iter()
                .filter(|other| other.id != prototype.id && prototype.is_same_family(other))
                .filter(|other| other.family_code != prototype.family_code)
                .map(|other| other.id.clone())
                .collect();
            if !respelled.is_empty() {
                repository
                    .save_family(respelled, family_code.clone())
                    .await?;
            }
        } else {
            prototype = prototype.with_known_family(&others);
        }
        repository.update(&prototype).await
    }
}

/// Use case that deletes a prototype of the user that nothing refers to.
pub struct DeletePrototype;

impl DeletePrototype {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U: PrototypeUowExt + Send>(
        unit_of_work: &mut U,
        id: &PrototypeId,
    ) -> Result<(), DomainError> {
        let mut repository = unit_of_work.prototype_repository();
        let prototype = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Prototype", id.to_string()))?;
        check_deletable(prototype.is_custom, repository.find_usage_count(id).await?)?;
        repository.delete(id).await
    }
}

/// Only what the user added can be deleted, and only when nothing refers to it.
pub(super) fn check_deletable(is_custom: bool, usage_count: i64) -> Result<(), DomainError> {
    if !is_custom {
        return Err(DomainError::business_rule(
            RefusalReason::Protected,
            "Protected entity cannot be deleted",
        ));
    }
    if usage_count > 0 {
        return Err(DomainError::business_rule(
            RefusalReason::InUse,
            format!("Entity is still in use ({usage_count})"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::LocalizedText;
    use crate::core::domain::identifiers::Identifier;
    use crate::prototypes::application::testing::FakeUow;
    use crate::prototypes::domain::prototype::MockPrototypeRepository;
    use pretty_assertions::assert_eq;

    fn input() -> PrototypeInput {
        PrototypeInput {
            railway_company_id: RailwayCompanyId::new_from_parts(&["fs"]),
            category: RollingStockCategory::Locomotive,
            series_code: "E.646".to_string(),
            variant_code: None,
            family_code: None,
            rolling_stock_type: Some("ELECTRIC_LOCOMOTIVE".to_string()),
            service_level: None,
            elements_count: None,
            is_permanently_coupled: None,
            is_motorized: true,
            default_is_dummy: false,
            texts: PrototypeTexts::default(),
        }
    }

    #[tokio::test]
    async fn it_should_take_the_sub_series_code_from_its_name() {
        let mut repository = MockPrototypeRepository::new();
        repository
            .expect_find_by_company()
            .returning(|_| Ok(vec![]));
        repository
            .expect_insert()
            .withf(|prototype| {
                prototype.is_custom && prototype.variant_code.as_deref() == Some("2")
            })
            .times(1)
            .returning(|_| Ok(()));
        let mut input = input();
        input.texts.series_label = LocalizedText::in_language(Language::Italian, "2a serie");

        let mut uow = FakeUow::with_prototypes(repository);
        let id = CreatePrototype::execute(&mut uow, input)
            .await
            .expect("valid");

        assert_eq!(id.as_ref(), "trn:prototype:fs-e646-2");
    }

    fn e646(id: &str, family: Option<&str>) -> Prototype {
        Prototype {
            family_code: family.map(str::to_string),
            ..Prototype::for_test(id, RollingStockCategory::Locomotive, "E.646")
        }
    }

    /// Saves the first of two prototypes with the family `E.646`, which the second one has.
    async fn save_in_family(current: Prototype, respelled: usize) {
        let id = current.id.clone();
        let company = vec![current.clone(), e646("fs-e646-2", Some("e.646"))];
        let mut repository = MockPrototypeRepository::new();
        repository
            .expect_find_by_id()
            .returning(move |_| Ok(Some(current.clone())));
        repository
            .expect_find_by_company()
            .returning(move |_| Ok(company.clone()));
        repository
            .expect_save_family()
            .withf(|ids, family| {
                ids.iter().map(PrototypeId::as_ref).collect::<Vec<_>>()
                    == ["trn:prototype:fs-e646-2"]
                    && family == "E.646"
            })
            .times(respelled)
            .returning(|_, _| Ok(()));
        let expected = if respelled > 0 { "E.646" } else { "e.646" };
        repository
            .expect_update()
            .withf(move |prototype| prototype.family_code.as_deref() == Some(expected))
            .times(1)
            .returning(|_| Ok(()));

        let input = PrototypeInput {
            family_code: Some("E.646".to_string()),
            ..input()
        };
        UpdatePrototype::execute(&mut FakeUow::with_prototypes(repository), &id, input)
            .await
            .expect("valid");
    }

    #[tokio::test]
    async fn it_should_join_a_family_as_it_is_spelled() {
        save_in_family(e646("fs-e646-1", None), 0).await;
    }

    #[tokio::test]
    async fn it_should_change_the_spelling_of_the_whole_family() {
        save_in_family(e646("fs-e646-1", Some("e.646")), 1).await;
    }

    #[test]
    fn it_should_give_a_locomotive_no_service_level() {
        let mut input = input();
        input.service_level = Some(ServiceLevel::First);
        assert!(matches!(
            input.into_prototype(),
            Err(DomainError::Validation { .. })
        ));
    }

    #[tokio::test]
    async fn it_should_not_change_the_category_of_a_prototype_in_use() {
        let current = Prototype::for_test("fs-e646", RollingStockCategory::Railcar, "E.646");
        let id = current.id.clone();
        let mut repository = MockPrototypeRepository::new();
        repository
            .expect_find_by_id()
            .returning(move |_| Ok(Some(current.clone())));
        repository.expect_find_usage_count().returning(|_| Ok(1));
        repository.expect_update().times(0);

        let mut uow = FakeUow::with_prototypes(repository);
        let result = UpdatePrototype::execute(&mut uow, &id, input()).await;

        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));
    }

    #[test]
    fn it_should_delete_only_unused_custom_entities() {
        assert!(check_deletable(true, 0).is_ok());
        assert!(check_deletable(true, 1).is_err());
        assert!(check_deletable(false, 0).is_err());
    }
}
