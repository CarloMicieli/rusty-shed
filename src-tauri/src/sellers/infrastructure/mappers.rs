use crate::core::domain::address::AddressFields;
use crate::core::domain::metadata::Metadata;
use crate::sellers::domain::seller::Seller;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::infrastructure::entities::SellerRow;
use chrono::{DateTime, Utc};

impl From<SellerRow> for Seller {
    fn from(row: SellerRow) -> Self {
        let address_fields = AddressFields {
            street: row.street_address,
            extended: row.extended_address,
            city: row.city,
            region: row.state_region,
            postal: row.postal_code,
            country: row.country_code,
        };
        // An unreadable country must not hide the other parts of the address
        let address = address_fields.clone().into_address().unwrap_or_else(|_| {
            AddressFields {
                country: None,
                ..address_fields
            }
            .into_address()
            .unwrap_or_default()
        });

        // Parse timestamps from DB (stored as RFC3339 strings)
        let created_at = DateTime::parse_from_rfc3339(&row.created_at)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());
        let updated_at = DateTime::parse_from_rfc3339(&row.updated_at)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        let metadata = Metadata {
            version: row.version as u8,
            created_at,
            updated_at,
        };

        Seller {
            id: SellerId(row.id),
            name: row.name,
            seller_type: row.seller_type,
            email: row.email,
            phone: row.phone,
            website_url: row.website_url,
            address,
            metadata,
            is_system_seeded: row.is_system_seeded != 0,
            pending_events: Vec::new(),
        }
    }
}
