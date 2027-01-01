use crate::core::domain::domain_error::DomainError;

/// The inventory that stock goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventoryChoice<I> {
    Existing(I),
    /// The one there is, or a new one with this name when there is none yet.
    Default {
        name: String,
    },
}

impl<I> InventoryChoice<I> {
    /// Without an identifier, the default inventory needs a name in case it has to be created.
    pub fn new(id: Option<I>, default_name: Option<String>) -> Result<Self, DomainError> {
        if let Some(id) = id {
            return Ok(Self::Existing(id));
        }
        default_name
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .map(|name| Self::Default { name })
            .ok_or_else(|| DomainError::validation_general("An inventory is required"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_prefer_the_inventory_that_was_chosen() {
        let chosen = InventoryChoice::new(Some(1), Some("My track".to_string()));
        assert_eq!(chosen.unwrap(), InventoryChoice::Existing(1));
    }

    #[test]
    fn it_should_need_a_name_for_the_default_inventory() {
        let named = InventoryChoice::<u8>::new(None, Some(" My track ".to_string()));
        let name = "My track".to_string();
        assert_eq!(named.unwrap(), InventoryChoice::Default { name });

        for name in [None, Some("  ".to_string())] {
            assert!(InventoryChoice::<u8>::new(None, name).is_err());
        }
    }
}
