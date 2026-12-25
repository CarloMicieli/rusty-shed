use crate::core::domain::address::{Address, AddressFields};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::metadata::Metadata;
use crate::sellers::domain::SellersUowExt;
use crate::sellers::domain::seller::Seller;
use crate::sellers::domain::seller_event::SellerEvent;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::domain::seller_type::SellerType;
use chrono::{DateTime, Utc};

pub struct UpdateSellerUseCase;

impl UpdateSellerUseCase {
    /// Updates an existing seller and persists the changes using the provided unit of work.
    ///
    /// A renamed seller keeps its id, because purchases and archives refer to it.
    ///
    /// # Arguments
    /// - `unit_of_work`: The unit of work providing access to the sellers repository.
    /// - `input`: The input data required to update the seller.
    ///
    /// # Returns
    /// - `Ok(Seller)` if the operation was successful, containing the updated seller.
    /// - `Err(DomainError::Conflict)` if the new name is too similar to the one of another seller.
    /// - `Err(DomainError)` if an error occurred during the operation.
    ///
    /// # Type Parameters
    /// - `U`: Unit of work type implementing `SellersUowExt` and `Send`.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: UpdateSellerInput,
    ) -> Result<Seller, DomainError>
    where
        U: SellersUowExt + Send,
    {
        let mut repo = unit_of_work.sellers_repository();
        let sellers = repo.list().await?;
        // Sellers that are similar already, for example imported ones, can still be edited
        let is_renamed = !sellers
            .iter()
            .any(|s| s.id == input.id && s.has_similar_name(&input.name));
        if is_renamed && sellers.iter().any(|s| s.has_similar_name(&input.name)) {
            return Err(DomainError::conflict(
                "A seller with a very similar name already exists",
            ));
        }

        let now = Utc::now();
        let created_at = input.created_at.unwrap_or(now);
        let address_fields = AddressFields {
            street: input.street_address.clone(),
            extended: input.extended_address.clone(),
            city: input.city.clone(),
            region: input.state_region.clone(),
            postal: input.postal_code.clone(),
            country: input.country_code.clone(),
        };
        let needs_country = address_fields.street.is_some()
            && address_fields.city.is_some()
            && address_fields.postal.is_some();
        let address = Address::try_from(address_fields).ok();
        if address.is_none() && needs_country {
            // Saving without the address would erase its other values
            return Err(DomainError::validation(
                "a seller with an address needs a valid country code",
            ));
        }

        let metadata = Metadata {
            version: 0,
            created_at,
            updated_at: now,
        };

        let seller = Seller {
            id: input.id.clone(),
            name: input.name,
            seller_type: input.seller_type,
            email: input.email,
            phone: input.phone,
            website_url: input.website_url,
            address,
            metadata,
            is_system_seeded: false,
            pending_events: Vec::new(),
        };

        let mut seller = seller;
        seller.pending_events.push(SellerEvent::Updated {
            aggregate_id: seller.id.clone(),
            name: seller.name.clone(),
            seller_type: seller.seller_type.clone(),
            email: seller.email.clone(),
            phone: seller.phone.clone(),
            website_url: seller.website_url.clone(),
            address: seller.address.clone(),
            metadata: seller.metadata,
        });

        repo.save(&mut seller).await?;

        Ok(seller)
    }
}

#[derive(Debug, Clone, specta::Type, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSellerInput {
    pub id: SellerId,
    pub name: String,
    pub seller_type: SellerType,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub website_url: Option<String>,
    pub street_address: Option<String>,
    pub extended_address: Option<String>,
    pub city: Option<String>,
    pub state_region: Option<String>,
    pub postal_code: Option<String>,
    pub country_code: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::domain_error::DomainError;
    use crate::core::domain::identifiers::Identifier;
    use crate::sellers::application::testing::FakeUow;
    use crate::sellers::domain::MockSellersRepository;
    use pretty_assertions::assert_eq;

    fn base_input() -> UpdateSellerInput {
        UpdateSellerInput {
            id: SellerId::new_from_parts(&["test-shop"]),
            name: "Test Shop".into(),
            seller_type: SellerType::Shop,
            email: Some("shop@example.com".into()),
            phone: None,
            website_url: None,
            street_address: None,
            extended_address: None,
            city: None,
            state_region: None,
            postal_code: None,
            country_code: None,
            created_at: None,
        }
    }

    fn seller(id: &str, name: &str) -> Seller {
        Seller {
            id: SellerId::new_from_parts(&[id]),
            name: name.into(),
            seller_type: SellerType::Shop,
            email: None,
            phone: None,
            website_url: None,
            address: None,
            metadata: Metadata::default(),
            is_system_seeded: false,
            pending_events: Vec::new(),
        }
    }

    /// Runs the update of `test-shop` to the name `Test Shop` with the given stored sellers.
    async fn update(stored: Vec<Seller>, expected_saves: usize) -> Result<Seller, DomainError> {
        let mut repo = MockSellersRepository::new();
        repo.expect_list().return_once(|| Ok(stored));
        repo.expect_save()
            .times(expected_saves)
            .returning(|_| Ok(()));

        let mut uow = FakeUow::with_sellers_repo(Box::new(repo));
        UpdateSellerUseCase::execute(&mut uow, base_input()).await
    }

    #[tokio::test]
    async fn it_should_save_the_seller_when_the_id_matches_the_slug() {
        let result = update(vec![seller("test-shop", "Test Shop")], 1).await;

        assert_eq!(result.expect("seller should be saved").name, "Test Shop");
    }

    #[tokio::test]
    async fn it_should_keep_the_id_of_a_renamed_seller() {
        let renamed = update(vec![seller("test-shop", "Old Name")], 1)
            .await
            .expect("seller should be renamed");

        assert_eq!(renamed.id.as_ref(), "trn:seller:test-shop");
        assert_eq!(renamed.name, "Test Shop");
    }

    #[tokio::test]
    async fn it_should_refuse_a_rename_to_the_name_of_another_seller() {
        let stored = vec![
            seller("test-shop", "Old Name"),
            seller("other", "test-shop"),
        ];

        let result = update(stored, 0).await;

        assert!(matches!(result, Err(DomainError::Conflict { .. })));
    }

    #[tokio::test]
    async fn it_should_still_update_a_seller_that_shares_its_name() {
        let stored = vec![
            seller("test-shop", "Test Shop"),
            seller("other", "Test Shop"),
        ];

        assert!(update(stored, 1).await.is_ok());
    }
}
