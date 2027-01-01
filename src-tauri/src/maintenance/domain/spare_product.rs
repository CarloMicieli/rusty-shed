use super::MaintenanceEventId;
use super::spare_part_type::SparePartType;
use super::spare_product_id::SpareProductId;
use super::spare_purchase::{SparePurchase, SparePurchaseDetails};
use super::spare_purchase_id::SparePurchaseId;
use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::validation::{ValidationError, ValidationErrorParam};
use chrono::NaiveDate;
use std::borrow::Cow;
use std::collections::HashMap;

/// A service needs more pieces than there are.
pub const INSUFFICIENT_STOCK: &str = "error_insufficient_stock";
/// A purchase cannot shrink, as its pieces were already used.
pub const PIECES_ALREADY_USED: &str = "error_pieces_already_used";

/// Changes to a [`SpareProduct`] still to be stored (ADR 0007).
#[derive(Debug, Clone, PartialEq)]
pub enum SpareProductEvent {
    Created,
    DetailsChanged,
    PurchaseAdded(SparePurchase),
    PurchaseUpdated(SparePurchase),
    PurchaseRemoved(SparePurchaseId),
    Consumed {
        event_id: MaintenanceEventId,
        pieces: u32,
        date: NaiveDate,
    },
}

/// The attributes of a spare product.
#[derive(Debug, Clone, PartialEq)]
pub struct SpareProductDetails {
    pub name: String,
    pub manufacturer_id: ManufacturerId,
    pub product_code: Option<String>,
    pub description: Option<String>,
    pub part_type: SparePartType,
    /// Pieces in one package.
    pub package_size: u32,
}

impl SpareProductDetails {
    fn normalized(mut self) -> Result<Self, DomainError> {
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            return Err(DomainError::validation_general("Name is required"));
        }
        if self.package_size == 0 {
            return Err(DomainError::validation_general(
                "Package size must be greater than zero",
            ));
        }
        self.product_code = trimmed(self.product_code);
        self.description = trimmed(self.description);
        Ok(self)
    }
}

/// A text without the spaces around it, or `None` when nothing is left.
fn trimmed(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// Aggregate for a product bought in packages and used piece by piece.
///
/// It keeps the stock from going below zero, whatever is bought, corrected or used.
#[derive(Debug, Clone)]
pub struct SpareProduct {
    pub id: SpareProductId,
    pub details: SpareProductDetails,
    pub purchases: Vec<SparePurchase>,
    /// Pieces available.
    stock: i64,
    pending_events: Vec<SpareProductEvent>,
}

impl SpareProduct {
    /// Creates a new product, to be stored on the next save.
    pub fn new(id: SpareProductId, details: SpareProductDetails) -> Result<Self, DomainError> {
        let mut product = Self::restore(id, details.normalized()?, Vec::new(), 0);
        product.pending_events.push(SpareProductEvent::Created);
        Ok(product)
    }

    /// Rebuilds a product from storage.
    pub fn restore(
        id: SpareProductId,
        details: SpareProductDetails,
        purchases: Vec<SparePurchase>,
        stock: i64,
    ) -> Self {
        Self {
            id,
            details,
            purchases,
            stock,
            pending_events: Vec::new(),
        }
    }

    pub fn stock(&self) -> i64 {
        self.stock
    }

    pub fn pending_events(&self) -> &[SpareProductEvent] {
        &self.pending_events
    }

    /// Clears the pending events once they are stored.
    pub fn clear_events(&mut self) {
        self.pending_events.clear();
    }

    /// Changes the product. Past purchases keep the package size they were made with.
    pub fn change_details(&mut self, details: SpareProductDetails) -> Result<(), DomainError> {
        self.details = details.normalized()?;
        self.pending_events.push(SpareProductEvent::DetailsChanged);
        Ok(())
    }

    /// Records a purchase and adds its pieces to the stock.
    pub fn add_purchase(
        &mut self,
        id: SparePurchaseId,
        details: SparePurchaseDetails,
    ) -> Result<(), DomainError> {
        let purchase = SparePurchase::new(id, self.details.package_size, details)?;
        self.stock += purchase.pieces();
        self.purchases.push(purchase.clone());
        self.pending_events
            .push(SpareProductEvent::PurchaseAdded(purchase));
        Ok(())
    }

    /// Corrects a purchase, which keeps its package size, and the stock with it.
    pub fn update_purchase(
        &mut self,
        id: &SparePurchaseId,
        details: SparePurchaseDetails,
    ) -> Result<(), DomainError> {
        let index = self.purchase_index(id)?;
        let previous = &self.purchases[index];
        let purchase = SparePurchase::new(id.clone(), previous.package_size, details)?;
        self.stock = self.stock_after(purchase.pieces() - previous.pieces())?;
        self.purchases[index] = purchase.clone();
        self.pending_events
            .push(SpareProductEvent::PurchaseUpdated(purchase));
        Ok(())
    }

    /// Removes a purchase and takes its pieces out of the stock.
    pub fn remove_purchase(&mut self, id: &SparePurchaseId) -> Result<(), DomainError> {
        let index = self.purchase_index(id)?;
        self.stock = self.stock_after(-self.purchases[index].pieces())?;
        self.purchases.remove(index);
        self.pending_events
            .push(SpareProductEvent::PurchaseRemoved(id.clone()));
        Ok(())
    }

    /// Takes the pieces used by a service out of the stock.
    pub fn consume(
        &mut self,
        event_id: MaintenanceEventId,
        pieces: u32,
        date: NaiveDate,
    ) -> Result<(), DomainError> {
        if pieces == 0 {
            return Err(DomainError::validation_general(
                "The number of pieces used must be greater than zero",
            ));
        }
        let left = self.stock - i64::from(pieces);
        if left < 0 {
            return Err(stock_error(INSUFFICIENT_STOCK, self.stock, -left));
        }
        self.stock = left;
        self.pending_events.push(SpareProductEvent::Consumed {
            event_id,
            pieces,
            date,
        });
        Ok(())
    }

    fn stock_after(&self, difference: i64) -> Result<i64, DomainError> {
        match self.stock + difference {
            stock if stock < 0 => Err(stock_error(PIECES_ALREADY_USED, self.stock, -stock)),
            stock => Ok(stock),
        }
    }

    fn purchase_index(&self, id: &SparePurchaseId) -> Result<usize, DomainError> {
        self.purchases
            .iter()
            .position(|purchase| &purchase.id == id)
            .ok_or_else(|| DomainError::not_found("Spare purchase", id.to_string()))
    }
}

/// An error on the number of pieces, with the figures for the user interface to explain it.
fn stock_error(code: &'static str, available: i64, missing: i64) -> DomainError {
    let params = HashMap::from([
        (
            Cow::Borrowed("available"),
            ValidationErrorParam::Number(available),
        ),
        (
            Cow::Borrowed("missing"),
            ValidationErrorParam::Number(missing),
        ),
    ]);
    DomainError::validation_fields(HashMap::from([(
        "quantity".to_string(),
        vec![ValidationError {
            code: Cow::Borrowed(code),
            message: None,
            params,
        }],
    )]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::currency::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn date() -> NaiveDate {
        "2026-01-10".parse().expect("valid date")
    }

    fn details(package_size: u32) -> SpareProductDetails {
        SpareProductDetails {
            name: " Close couplers ".to_string(),
            manufacturer_id: "trn:manufacturer:roco".try_into().expect("valid id"),
            product_code: Some(" 40270 ".to_string()),
            description: Some("  ".to_string()),
            part_type: SparePartType::Couplers,
            package_size,
        }
    }

    fn packages(quantity: u32) -> SparePurchaseDetails {
        SparePurchaseDetails {
            seller_id: Some("trn:seller:shop".try_into().expect("valid id")),
            quantity,
            unit_price: MonetaryAmount::new(800, Currency::EUR),
            purchase_date: date(),
        }
    }

    fn with_purchase(quantity: u32) -> (SpareProduct, SparePurchaseId) {
        let mut product = SpareProduct::new(SpareProductId::default(), details(50)).expect("valid");
        let id = SparePurchaseId::default();
        product
            .add_purchase(id.clone(), packages(quantity))
            .expect("valid purchase");
        (product, id)
    }

    fn stock_failure(error: DomainError) -> (String, ValidationErrorParam) {
        let DomainError::ValidationError { fields, .. } = error else {
            panic!("expected a validation error, got {error:?}");
        };
        let error = &fields["quantity"][0];
        (error.code.to_string(), error.params["missing"].clone())
    }

    #[test]
    fn it_should_trim_texts_and_drop_blank_ones() {
        let product = SpareProduct::new(SpareProductId::default(), details(50)).expect("valid");
        assert_eq!(product.details.name, "Close couplers");
        assert_eq!(product.details.product_code.as_deref(), Some("40270"));
        assert_eq!(product.details.description, None);
        assert!(SpareProduct::new(SpareProductId::default(), details(0)).is_err());
    }

    #[test]
    fn it_should_count_every_package_in_pieces_and_total() {
        let (product, _) = with_purchase(2);
        assert_eq!(product.stock(), 100);
        assert_eq!(
            product.purchases[0].total_price(),
            MonetaryAmount::new(1_600, Currency::EUR)
        );
    }

    #[test]
    fn it_should_leave_past_purchases_alone_on_a_new_package_size() {
        let (mut product, id) = with_purchase(2);
        product.change_details(details(10)).expect("valid");
        assert_eq!(product.stock(), 100);

        // Even when the old purchase is corrected
        product.update_purchase(&id, packages(3)).expect("valid");
        assert_eq!(product.purchases[0].package_size, 50);
        product
            .add_purchase(SparePurchaseId::default(), packages(1))
            .expect("valid");
        assert_eq!(product.stock(), 160);
    }

    #[rstest]
    #[case(0, 800)]
    #[case(1, 0)]
    #[case(2, i64::MAX)]
    fn it_should_refuse_invalid_purchases(#[case] quantity: u32, #[case] price: i64) {
        let (mut product, _) = with_purchase(1);
        let mut purchase = packages(quantity);
        purchase.unit_price.amount = price;
        assert!(
            product
                .add_purchase(SparePurchaseId::default(), purchase)
                .is_err()
        );
        assert_eq!(product.stock(), 50);
    }

    #[test]
    fn it_should_not_use_more_pieces_than_there_are() {
        let (mut product, _) = with_purchase(1);
        product
            .consume(MaintenanceEventId::default(), 47, date())
            .expect("enough pieces");
        assert_eq!(product.stock(), 3);

        let error = product
            .consume(MaintenanceEventId::default(), 4, date())
            .expect_err("one piece short");
        assert_eq!(
            stock_failure(error),
            (
                INSUFFICIENT_STOCK.to_string(),
                ValidationErrorParam::Number(1)
            )
        );
        assert_eq!(product.stock(), 3);
        assert!(
            product
                .consume(MaintenanceEventId::default(), 0, date())
                .is_err()
        );
    }

    #[test]
    fn it_should_not_take_back_used_pieces_from_their_purchase() {
        let (mut product, id) = with_purchase(2);
        product
            .consume(MaintenanceEventId::default(), 60, date())
            .expect("enough pieces");

        let expected = |missing| {
            (
                PIECES_ALREADY_USED.to_string(),
                ValidationErrorParam::Number(missing),
            )
        };
        let error = product.update_purchase(&id, packages(1)).expect_err("used");
        assert_eq!(stock_failure(error), expected(10));
        let error = product.remove_purchase(&id).expect_err("used");
        assert_eq!(stock_failure(error), expected(60));
        assert_eq!((product.stock(), product.purchases.len()), (40, 1));
    }
}
