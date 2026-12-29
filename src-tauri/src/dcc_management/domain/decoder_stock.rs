use crate::catalog::domain::railway_model::{Control, DccInterface};
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::dcc_management::domain::DecoderId;

/// The units of a decoder that were bought, and those that went into vehicles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecoderStock {
    pub decoder_id: DecoderId,
    pub decoder_interface: DccInterface,
    /// Units over all the purchases.
    pub purchased: i64,
    /// Units taken from the stock, even by vehicles that were sold since.
    pub used: i64,
}

impl DecoderStock {
    /// Units that can still be installed.
    pub fn available(&self) -> i64 {
        (self.purchased - self.used).max(0)
    }

    /// Checks that a change to the purchases doesn't take away units already in use.
    ///
    /// Adding units is always possible, even when they still don't cover those in use.
    pub fn ensure_can_change_by(&self, units: i64) -> Result<(), DomainError> {
        if units < 0 && self.purchased + units < self.used {
            return Err(DomainError::conflict(
                RefusalReason::DecodersInstalled { units: self.used },
                format!("{} units of this decoder are already installed", self.used),
            ));
        }
        Ok(())
    }
}

/// What a vehicle has where the decoder goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecoderSlot {
    /// How the model left the factory, if known.
    pub control: Option<Control>,
    /// The socket of the model, if known.
    pub dcc_interface: Option<DccInterface>,
    pub decoder_id: Option<DecoderId>,
    /// Whether the decoder in it was taken from the stock.
    pub from_stock: bool,
}

impl DecoderSlot {
    /// Checks that the vehicle can have an address without saying which decoder it has.
    ///
    /// Only a model that left the factory with a decoder has one that the user may not know.
    pub fn ensure_has_factory_decoder(&self) -> Result<(), DomainError> {
        if self.control.is_some_and(|control| control.has_decoder()) {
            return Ok(());
        }
        Err(DomainError::validation(
            "a decoder is required for a vehicle that came without one",
        ))
    }

    /// Checks that a decoder can go into the vehicle, and tells whether it counts as taken from
    /// the stock.
    ///
    /// The decoder of a factory-fitted model came with it: it is never part of the stock.
    pub fn takes_from_stock(&self, stock: &DecoderStock) -> Result<bool, DomainError> {
        if self.decoder_id.as_ref() == Some(&stock.decoder_id) {
            return Ok(self.from_stock);
        }
        if self.control.is_some_and(|control| control.has_decoder()) {
            return Ok(false);
        }
        if let Some(socket) = self.dcc_interface
            && socket != stock.decoder_interface
        {
            return Err(DomainError::conflict(
                RefusalReason::DecoderMismatch {
                    decoder: stock.decoder_interface.to_string(),
                    socket: socket.to_string(),
                },
                format!(
                    "A {} decoder does not fit a {} socket",
                    stock.decoder_interface, socket
                ),
            ));
        }
        if stock.available() == 0 {
            return Err(DomainError::conflict(
                RefusalReason::OutOfStock,
                "This decoder is out of stock: record a purchase first",
            ));
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn decoder(code: &str) -> DecoderId {
        DecoderId::try_from(format!("trn:decoder:acme:{code}").as_str()).expect("valid id")
    }

    fn stock(purchased: i64, used: i64) -> DecoderStock {
        DecoderStock {
            decoder_id: decoder("d-100"),
            decoder_interface: DccInterface::Plux22,
            purchased,
            used,
        }
    }

    #[rstest]
    #[case::fits(Some(Control::DccReady), Some(DccInterface::Plux22), 1, Some(true))]
    #[case::unknown_socket(None, None, 1, Some(true))]
    #[case::other_socket(Some(Control::DccReady), Some(DccInterface::Nem652), 1, None)]
    #[case::out_of_stock(Some(Control::DccReady), Some(DccInterface::Plux22), 0, None)]
    #[case::fitted(Some(Control::DccFitted), Some(DccInterface::Nem652), 0, Some(false))]
    #[case::sound(Some(Control::DccSound), None, 5, Some(false))]
    fn it_should_install_in_an_empty_slot(
        #[case] control: Option<Control>,
        #[case] dcc_interface: Option<DccInterface>,
        #[case] purchased: i64,
        #[case] expected: Option<bool>,
    ) {
        let slot = DecoderSlot {
            control,
            dcc_interface,
            decoder_id: None,
            from_stock: false,
        };
        assert_eq!(slot.takes_from_stock(&stock(purchased, 0)).ok(), expected);
    }

    #[test]
    fn it_should_tell_which_socket_does_not_fit() {
        let slot = DecoderSlot {
            control: Some(Control::DccReady),
            dcc_interface: Some(DccInterface::Nem652),
            decoder_id: None,
            from_stock: false,
        };

        let Err(DomainError::Conflict { reason, .. }) = slot.takes_from_stock(&stock(1, 0)) else {
            panic!("expected a conflict");
        };
        assert_eq!(
            reason,
            RefusalReason::DecoderMismatch {
                decoder: DccInterface::Plux22.to_string(),
                socket: DccInterface::Nem652.to_string(),
            }
        );
    }

    #[rstest]
    #[case::from_stock(true)]
    #[case::from_before_the_stock(false)]
    fn it_should_keep_the_decoder_already_there(#[case] from_stock: bool) {
        let slot = DecoderSlot {
            control: Some(Control::DccReady),
            dcc_interface: Some(DccInterface::Nem652),
            decoder_id: Some(decoder("d-100")),
            from_stock,
        };
        assert_eq!(slot.takes_from_stock(&stock(0, 0)).ok(), Some(from_stock));
    }

    #[test]
    fn it_should_require_another_decoder_to_replace_one() {
        let slot = DecoderSlot {
            control: Some(Control::DccReady),
            dcc_interface: None,
            decoder_id: Some(decoder("d-200")),
            from_stock: true,
        };
        assert!(slot.takes_from_stock(&stock(2, 2)).is_err());
        assert_eq!(slot.takes_from_stock(&stock(3, 2)).ok(), Some(true));
    }

    #[rstest]
    #[case::spare_units(3, 1, -2, true)]
    #[case::units_in_use(3, 2, -2, false)]
    #[case::added(1, 5, 1, true)]
    #[case::unchanged(1, 5, 0, true)]
    fn it_should_keep_installed_decoders_covered_by_purchases(
        #[case] purchased: i64,
        #[case] used: i64,
        #[case] change: i64,
        #[case] allowed: bool,
    ) {
        let stock = stock(purchased, used);
        assert_eq!(stock.ensure_can_change_by(change).is_ok(), allowed);
    }
}
