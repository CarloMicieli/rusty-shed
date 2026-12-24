use crate::accessories::railway_tracks::application::{
    AddTrackPurchaseInput, AddTrackPurchaseUseCase,
};
use crate::accessories::railway_tracks::domain::{
    TrackId, TrackInventoryId, TrackPurchaseId, TracksInventoryUowExt,
};
use crate::accessories::scenery_kits::application::{
    AddSceneryPurchaseUseCase, SceneryPurchaseInput,
};
use crate::accessories::scenery_kits::domain::{
    SceneryId, SceneryInventoryId, SceneryInventoryUowExt, SceneryPurchaseId,
};
use crate::catalog::domain::railway_model::RailwayModelUowExt;
use crate::collecting::application::{
    AcquisitionItemInput, RecordAcquisition, RecordAcquisitionInput,
};
use crate::collecting::domain::{CollectionItemId, CollectionUowExt, PurchaseInfoId};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{IdProvider, Language, MonetaryAmount};
use crate::dcc_management::application::{AddDecoderPurchaseUseCase, DecoderPurchaseInput};
use crate::dcc_management::domain::{DccManagementUowExt, DecoderId, DecoderPurchaseId};
use crate::maintenance::application::spare_parts::AddSparePurchase;
use crate::maintenance::domain::{
    SparePartsUowExt, SpareProductId, SparePurchaseDetails, SparePurchaseId,
};
use crate::publications::application::PurchasePublicationUseCase;
use crate::publications::domain::{PublicationId, PublicationPurchase, PublicationsUowExt};
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// Products bought together from one seller on one day.
#[derive(Debug, Clone)]
pub struct RecordPurchaseInput {
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
    /// The language the descriptions of new railway models are written in.
    pub lang: Language,
    pub items: Vec<PurchaseItem>,
}

/// One product of a purchase, with only what differs from the others.
#[derive(Debug, Clone)]
pub enum PurchaseItem {
    RailwayModel(AcquisitionItemInput),
    Decoder {
        decoder_id: DecoderId,
        quantity: i64,
        /// Amount paid for each unit.
        unit_price: MonetaryAmount,
    },
    Publication {
        publication_id: PublicationId,
        price: MonetaryAmount,
    },
    Track {
        inventory_id: TrackInventoryId,
        track_id: TrackId,
        quantity: i64,
        /// Total amount paid.
        price: MonetaryAmount,
    },
    Scenery {
        inventory_id: SceneryInventoryId,
        scenery_id: SceneryId,
        quantity: i64,
        /// Total amount paid.
        price: MonetaryAmount,
    },
    SparePart {
        spare_product_id: SpareProductId,
        /// Number of packages.
        quantity: u32,
        /// Price of one package.
        unit_price: MonetaryAmount,
    },
}

/// Records a purchase by running the use case of each kind of product.
pub struct RecordPurchase;

impl RecordPurchase {
    /// Nothing is committed here: the caller commits once, after every item.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        input: RecordPurchaseInput,
    ) -> Result<(), DomainError>
    where
        U: CollectionUowExt
            + RailwayModelUowExt
            + DccManagementUowExt
            + PublicationsUowExt
            + TracksInventoryUowExt
            + SceneryInventoryUowExt
            + SparePartsUowExt
            + Send,
        P: IdProvider<DecoderPurchaseId>
            + IdProvider<TrackPurchaseId>
            + IdProvider<SceneryPurchaseId>
            + IdProvider<SparePurchaseId>
            + IdProvider<CollectionItemId>
            + IdProvider<PurchaseInfoId>
            + Clone,
    {
        let RecordPurchaseInput {
            seller_id,
            purchase_date,
            lang,
            items,
        } = input;
        if items.is_empty() {
            return Err(DomainError::validation_general("A purchase needs an item"));
        }

        let mut models = Vec::new();
        for item in items {
            match item {
                // The collection is saved once for all of them
                PurchaseItem::RailwayModel(model) => models.push(model),
                PurchaseItem::Decoder {
                    decoder_id,
                    quantity,
                    unit_price,
                } => {
                    let input = DecoderPurchaseInput {
                        decoder_id,
                        quantity,
                        unit_price,
                        seller_id: required(&seller_id)?,
                        purchase_date,
                    };
                    AddDecoderPurchaseUseCase::execute(unit_of_work, id_provider.clone(), input)
                        .await?;
                }
                PurchaseItem::Publication {
                    publication_id,
                    price,
                } => {
                    let purchase = PublicationPurchase {
                        price,
                        seller_id: seller_id.clone(),
                        purchase_date,
                    };
                    PurchasePublicationUseCase::execute(unit_of_work, &publication_id, purchase)
                        .await?;
                }
                PurchaseItem::Track {
                    inventory_id,
                    track_id,
                    quantity,
                    price,
                } => {
                    let input = AddTrackPurchaseInput {
                        id: inventory_id,
                        track_id,
                        quantity,
                        price,
                        seller_id: seller_id.clone(),
                        purchase_date,
                    };
                    AddTrackPurchaseUseCase::execute(unit_of_work, id_provider.clone(), input)
                        .await?;
                }
                PurchaseItem::Scenery {
                    inventory_id,
                    scenery_id,
                    quantity,
                    price,
                } => {
                    let input = SceneryPurchaseInput {
                        scenery_id,
                        quantity,
                        price,
                        seller_id: seller_id.clone(),
                        purchase_date,
                    };
                    AddSceneryPurchaseUseCase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        &inventory_id,
                        input,
                    )
                    .await?;
                }
                PurchaseItem::SparePart {
                    spare_product_id,
                    quantity,
                    unit_price,
                } => {
                    let details = SparePurchaseDetails {
                        seller_id: required(&seller_id)?,
                        quantity,
                        unit_price,
                        purchase_date,
                    };
                    AddSparePurchase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        &spare_product_id,
                        details,
                    )
                    .await?;
                }
            }
        }

        if !models.is_empty() {
            let input = RecordAcquisitionInput {
                seller_id,
                purchase_date,
                lang,
                items: models,
            };
            RecordAcquisition::execute(
                unit_of_work,
                id_provider.clone(),
                id_provider.clone(),
                input,
            )
            .await?;
        }
        Ok(())
    }
}

/// Decoders and spare parts always have a seller when they are bought.
fn required(seller_id: &Option<SellerId>) -> Result<SellerId, DomainError> {
    seller_id
        .clone()
        .ok_or_else(|| DomainError::validation_general("Decoders and spare parts need a seller"))
}
