use super::pricing::PurchaseQuote;
use super::value_purchase::ValuePurchase;
use crate::accessories::application::InventoryChoice;
use crate::accessories::application::railway_tracks::{
    AddTrackPurchaseInput, AddTrackPurchaseUseCase, ChooseTrackInventoryUseCase,
};
use crate::accessories::application::scenery_kits::{
    AddSceneryPurchaseUseCase, ChooseSceneryInventoryUseCase, SceneryPurchaseInput,
};
use crate::accessories::domain::railway_tracks::{
    TrackId, TrackInventoryId, TrackPurchaseId, TracksInventoryUowExt,
};
use crate::accessories::domain::scenery_kits::{
    SceneryId, SceneryInventoryId, SceneryInventoryUowExt, SceneryPurchaseId,
};
use crate::catalog::domain::railway_model::RailwayModelUowExt;
use crate::collecting::application::{
    AcquisitionItemInput, RecordAcquisition, RecordAcquisitionInput,
};
use crate::collecting::domain::{CollectionItemId, CollectionUowExt, PurchaseInfoId};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, IdProvider, MonetaryAmount};
use crate::dcc_management::application::{AddDecoderPurchaseUseCase, DecoderPurchaseInput};
use crate::dcc_management::domain::{DccManagementUowExt, DecoderId, DecoderPurchaseId};
use crate::maintenance::application::spare_parts::AddSparePurchase;
use crate::maintenance::domain::{
    SparePartsUowExt, SpareProductId, SparePurchaseDetails, SparePurchaseId,
};
use crate::prototypes::domain::livery::LiveryUowExt;
use crate::prototypes::domain::prototype::PrototypeUowExt;
use crate::publications::application::PurchasePublicationUseCase;
use crate::publications::domain::{PublicationId, PublicationPurchase, PublicationsUowExt};
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
use crate::sellers::domain::SellersUowExt;
use crate::sellers::domain::seller_id::SellerId;
use chrono::NaiveDate;

/// Products bought together from one seller on one day.
#[derive(Debug, Clone)]
pub struct RecordPurchaseInput {
    pub seller_id: Option<SellerId>,
    pub purchase_date: NaiveDate,
    pub items: Vec<PurchaseItem>,
}

/// One product of a purchase, with only what differs from the others.
#[derive(Debug, Clone)]
pub enum PurchaseItem {
    RailwayModel(Box<AcquisitionItemInput>),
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
        inventory: InventoryChoice<TrackInventoryId>,
        track_id: TrackId,
        quantity: i64,
        /// Total amount paid.
        price: MonetaryAmount,
    },
    Scenery {
        inventory: InventoryChoice<SceneryInventoryId>,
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

impl PurchaseItem {
    /// The currency the item was paid in, if its price is known.
    fn currency(&self) -> Option<Currency> {
        let price = match self {
            // A pre-order is converted when it is received
            Self::RailwayModel(model) if model.details.preorder.is_some() => return None,
            Self::RailwayModel(model) => &model.price,
            Self::Publication { price, .. }
            | Self::Track { price, .. }
            | Self::Scenery { price, .. }
            | Self::Decoder {
                unit_price: price, ..
            }
            | Self::SparePart {
                unit_price: price, ..
            } => price,
        };
        (price.amount > 0).then_some(price.currency)
    }
}

impl RecordPurchaseInput {
    /// The currencies of the items, for the quote the purchase is recorded with.
    pub fn currencies(&self) -> Vec<Currency> {
        self.items
            .iter()
            .filter_map(PurchaseItem::currency)
            .collect()
    }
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
        quote: &PurchaseQuote,
    ) -> Result<(), DomainError>
    where
        U: CollectionUowExt
            + RailwayModelUowExt
            + PrototypeUowExt
            + LiveryUowExt
            + DccManagementUowExt
            + PublicationsUowExt
            + TracksInventoryUowExt
            + SceneryInventoryUowExt
            + SparePartsUowExt
            + PurchaseValuesUowExt
            + SellersUowExt
            + Send,
        P: IdProvider<DecoderPurchaseId>
            + IdProvider<TrackInventoryId>
            + IdProvider<TrackPurchaseId>
            + IdProvider<SceneryInventoryId>
            + IdProvider<SceneryPurchaseId>
            + IdProvider<SparePurchaseId>
            + IdProvider<CollectionItemId>
            + IdProvider<PurchaseInfoId>
            + Clone,
    {
        let RecordPurchaseInput {
            seller_id,
            purchase_date,
            items,
        } = input;
        if items.is_empty() {
            return Err(DomainError::validation_general("A purchase needs an item"));
        }

        let mut models = Vec::new();
        let mut recorded = Vec::new();
        for item in items {
            match item {
                // The collection is saved once for all of them
                PurchaseItem::RailwayModel(model) => models.push(*model),
                PurchaseItem::Decoder {
                    decoder_id,
                    quantity,
                    unit_price,
                } => {
                    let input = DecoderPurchaseInput {
                        decoder_id,
                        quantity,
                        unit_price,
                        seller_id: seller_id.clone(),
                        purchase_date,
                    };
                    let id = AddDecoderPurchaseUseCase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        input,
                    )
                    .await?;
                    recorded.push((PurchaseKind::Decoder, id.to_string()));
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
                    recorded.push((PurchaseKind::Publication, publication_id.to_string()));
                }
                PurchaseItem::Track {
                    inventory,
                    track_id,
                    quantity,
                    price,
                } => {
                    let id = ChooseTrackInventoryUseCase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        inventory,
                    )
                    .await?;
                    let input = AddTrackPurchaseInput {
                        id,
                        track_id,
                        quantity,
                        price,
                        seller_id: seller_id.clone(),
                        purchase_date,
                    };
                    let id =
                        AddTrackPurchaseUseCase::execute(unit_of_work, id_provider.clone(), input)
                            .await?;
                    recorded.push((PurchaseKind::Track, id.to_string()));
                }
                PurchaseItem::Scenery {
                    inventory,
                    scenery_id,
                    quantity,
                    price,
                } => {
                    let inventory_id = ChooseSceneryInventoryUseCase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        inventory,
                    )
                    .await?;
                    let input = SceneryPurchaseInput {
                        scenery_id,
                        quantity,
                        price,
                        seller_id: seller_id.clone(),
                        purchase_date,
                    };
                    let id = AddSceneryPurchaseUseCase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        &inventory_id,
                        input,
                    )
                    .await?;
                    recorded.push((PurchaseKind::Scenery, id.to_string()));
                }
                PurchaseItem::SparePart {
                    spare_product_id,
                    quantity,
                    unit_price,
                } => {
                    let details = SparePurchaseDetails {
                        seller_id: seller_id.clone(),
                        quantity,
                        unit_price,
                        purchase_date,
                    };
                    let id = AddSparePurchase::execute(
                        unit_of_work,
                        id_provider.clone(),
                        &spare_product_id,
                        details,
                    )
                    .await?;
                    recorded.push((PurchaseKind::SparePart, id.to_string()));
                }
            }
        }

        if !models.is_empty() {
            let input = RecordAcquisitionInput {
                seller_id: seller_id.clone(),
                purchase_date,
                items: models,
            };
            let ids = RecordAcquisition::execute(
                unit_of_work,
                id_provider.clone(),
                id_provider.clone(),
                input,
            )
            .await?;
            recorded.extend(
                ids.iter()
                    .map(|id| (PurchaseKind::RailwayModel, id.to_string())),
            );
        }

        for (kind, id) in recorded {
            ValuePurchase::execute(unit_of_work, kind, &id, quote).await?;
        }
        FavouriteFrequentSeller::execute(unit_of_work, seller_id.as_ref()).await
    }
}
