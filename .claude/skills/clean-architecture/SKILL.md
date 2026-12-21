---
name: clean-architecture
description: Use this skill when designing system architecture, organizing code by layers, implementing domain-driven design, separating concerns, defining bounded contexts, or when the user asks about architecture decisions, code organization, DDD, or separation of concerns.
version: 1.0.0
---

# Clean Architecture & Domain-Driven Design

This skill provides comprehensive guidelines for designing and implementing systems using Clean Architecture principles and Domain-Driven Design (DDD) in a Tauri 2.0 + Rust + Svelte context.

## When This Skill Applies

Use this skill when:

- Designing new features or modules
- Organizing code into layers and bounded contexts
- Making architectural decisions
- Implementing domain models, entities, value objects
- Defining use cases or application services
- Creating adapters for external systems (DB, API, UI)
- User mentions: architecture, DDD, clean architecture, layers, domain model, bounded context

## Core Principles

### The Dependency Rule

**Dependencies point inward**. Inner layers never depend on outer layers.

```
┌─────────────────────────────────────────┐
│         Infrastructure (Adapters)       │ ← DB, File system, Tauri commands (`interface/`)
├─────────────────────────────────────────┤
│         Application (Use Cases)         │ ← Orchestration, workflows
├─────────────────────────────────────────┤
│         Domain (Business Logic)         │ ← Entities, Value Objects, Rules
└─────────────────────────────────────────┘
```

### Layer Responsibilities

**Domain Layer (Core)**

- Pure business logic and rules
- No dependencies on frameworks or external systems
- Entities, Value Objects, Aggregates, Domain Events
- Domain Services for operations that don't belong to entities
- Repository interfaces (not implementations)

**Application Layer**

- Use cases and application services
- Orchestrates domain objects to fulfill use cases
- Depends only on domain layer
- Defines interfaces for infrastructure (ports)
- Transaction boundaries

**Infrastructure Layer (Adapters)**

- Implements repository interfaces
- Database access (persistence adapter)
- File system, HTTP clients, external APIs
- Framework-specific code

**Interface Layer**

- Tauri command handlers and their argument types
- Validates input, calls a use case, maps failures to `CommandError`

## Tauri 2.0 Clean Architecture

### Directory Structure

```
src-tauri/src/
├── main.rs                      # App entry point
├── lib.rs                       # Command registration and app setup
├── state.rs                     # AppState
├── core/                        # Shared domain, infrastructure and interface code
├── <bounded_context>/           # e.g., catalog, collecting, sellers
│   ├── domain/                  # Entities, value objects, events, repository traits
│   ├── application/             # One file per use case, plus ports
│   ├── infrastructure/          # Repository implementations, sqlx entities, mappers
│   └── interface/               # Tauri command handlers and their argument types
```

`src-tauri/src/sellers/` is a compact example of the full layout.

## Domain Layer Patterns

### Entities

Entities have identity and lifecycle. Their identity persists beyond their attributes.

```rust
// domain/model.rs
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct CatalogItem {
    id: CatalogItemId,
    brand: Brand,
    item_number: ItemNumber,
    description: String,
    scale: Scale,
    price: Option<Price>,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl CatalogItem {
    /// Creates a new catalog item.
    pub fn new(
        brand: Brand,
        item_number: ItemNumber,
        description: String,
        scale: Scale,
    ) -> Self {
        Self {
            id: CatalogItemId::new(),
            brand,
            item_number,
            description,
            scale,
            price: None,
            created_at: chrono::Utc::now(),
        }
    }

    pub fn id(&self) -> &CatalogItemId {
        &self.id
    }

    pub fn set_price(&mut self, price: Price) -> Result<(), DomainError> {
        // Business rule: price must be positive
        if price.amount() <= 0.0 {
            return Err(DomainError::InvalidPrice);
        }
        self.price = Some(price);
        Ok(())
    }

    pub fn description(&self) -> &str {
        &self.description
    }
}
```

### Value Objects

Value objects have no identity. They are defined by their attributes and are immutable.

```rust
// domain/value_objects.rs
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ItemNumber(String);

impl ItemNumber {
    /// Creates a new item number.
    ///
    /// # Errors
    /// Returns error if the item number format is invalid.
    pub fn new(value: String) -> Result<Self, DomainError> {
        if value.trim().is_empty() {
            return Err(DomainError::InvalidItemNumber("Cannot be empty".into()));
        }

        if value.len() > 50 {
            return Err(DomainError::InvalidItemNumber("Too long".into()));
        }

        Ok(Self(value))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ItemNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Price {
    amount: f64,
    currency: Currency,
}

impl Price {
    pub fn new(amount: f64, currency: Currency) -> Result<Self, DomainError> {
        if amount < 0.0 {
            return Err(DomainError::InvalidPrice);
        }
        Ok(Self { amount, currency })
    }

    pub fn amount(&self) -> f64 {
        self.amount
    }

    pub fn currency(&self) -> Currency {
        self.currency
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    USD,
    EUR,
    GBP,
}
```

### Repository Traits (Domain Layer)

Define interfaces in domain, implement in infrastructure.

```rust
// domain/repository.rs
use async_trait::async_trait;

#[async_trait]
pub trait CatalogRepository {
    /// Finds a catalog item by ID.
    async fn find_by_id(&self, id: &CatalogItemId) -> Result<Option<CatalogItem>, RepositoryError>;

    /// Saves a catalog item.
    async fn save(&self, item: &CatalogItem) -> Result<(), RepositoryError>;

    /// Finds all catalog items matching criteria.
    async fn find_all(&self, criteria: CatalogCriteria) -> Result<Vec<CatalogItem>, RepositoryError>;

    /// Deletes a catalog item.
    async fn delete(&self, id: &CatalogItemId) -> Result<(), RepositoryError>;
}

pub struct CatalogCriteria {
    pub brand: Option<Brand>,
    pub scale: Option<Scale>,
    pub search: Option<String>,
}
```

### Domain Services

Operations that don't naturally belong to a single entity.

```rust
// domain/service.rs
pub struct CatalogService;

impl CatalogService {
    /// Validates that an item number is unique within a brand.
    pub async fn is_item_number_unique(
        &self,
        brand: &Brand,
        item_number: &ItemNumber,
        repo: &dyn CatalogRepository,
    ) -> Result<bool, RepositoryError> {
        let criteria = CatalogCriteria {
            brand: Some(brand.clone()),
            scale: None,
            search: Some(item_number.value().to_string()),
        };

        let items = repo.find_all(criteria).await?;
        Ok(items.is_empty())
    }
}
```

## Application Layer Patterns

### Use Cases

Each use case represents a single application operation.

```rust
// application/add_catalog_item.rs
use crate::catalog::domain::*;

pub struct AddCatalogItemUseCase<R: CatalogRepository> {
    repository: R,
    service: CatalogService,
}

impl<R: CatalogRepository> AddCatalogItemUseCase<R> {
    pub fn new(repository: R, service: CatalogService) -> Self {
        Self { repository, service }
    }

    /// Adds a new catalog item.
    ///
    /// # Errors
    /// Returns error if validation fails or persistence fails.
    pub async fn execute(
        &self,
        request: AddCatalogItemRequest,
    ) -> Result<CatalogItemId, ApplicationError> {
        // Validate input
        let brand = Brand::from_str(&request.brand)?;
        let item_number = ItemNumber::new(request.item_number)?;
        let scale = Scale::from_str(&request.scale)?;

        // Business rule: item number must be unique per brand
        if !self.service.is_item_number_unique(&brand, &item_number, &self.repository).await? {
            return Err(ApplicationError::DuplicateItemNumber);
        }

        // Create entity
        let mut item = CatalogItem::new(brand, item_number, request.description, scale);

        // Set optional price
        if let Some(price_value) = request.price {
            let price = Price::new(price_value, Currency::USD)?;
            item.set_price(price)?;
        }

        // Persist
        self.repository.save(&item).await?;

        Ok(item.id().clone())
    }
}

#[derive(Debug)]
pub struct AddCatalogItemRequest {
    pub brand: String,
    pub item_number: String,
    pub description: String,
    pub scale: String,
    pub price: Option<f64>,
}
```

### Data Transfer Objects (DTOs)

```rust
// application/dto.rs
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Serialize, Deserialize, Type)]
pub struct CatalogItemDto {
    pub id: String,
    pub brand: String,
    pub item_number: String,
    pub description: String,
    pub scale: String,
    pub price: Option<f64>,
    pub currency: Option<String>,
}

impl From<CatalogItem> for CatalogItemDto {
    fn from(item: CatalogItem) -> Self {
        Self {
            id: item.id().to_string(),
            brand: item.brand().to_string(),
            item_number: item.item_number().value().to_string(),
            description: item.description().to_string(),
            scale: item.scale().to_string(),
            price: item.price().map(|p| p.amount()),
            currency: item.price().map(|p| p.currency().to_string()),
        }
    }
}
```

## Infrastructure Layer Patterns

### Repository Implementation

```rust
// infrastructure/repositories.rs
use async_trait::async_trait;
use sqlx::SqlitePool;
use crate::catalog::domain::*;
use crate::catalog::infrastructure::entities::*;

pub struct SqliteCatalogRepository {
    pool: SqlitePool,
}

impl SqliteCatalogRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CatalogRepository for SqliteCatalogRepository {
    async fn find_by_id(&self, id: &CatalogItemId) -> Result<Option<CatalogItem>, RepositoryError> {
        let entity = sqlx::query_as::<_, CatalogItemEntity>(
            "SELECT * FROM catalog_items WHERE id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match entity {
            Some(e) => Ok(Some(e.try_into()?)),
            None => Ok(None),
        }
    }

    async fn save(&self, item: &CatalogItem) -> Result<(), RepositoryError> {
        let entity = CatalogItemEntity::from(item.clone());

        sqlx::query(
            "INSERT INTO catalog_items (id, brand, item_number, description, scale, price, currency, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                brand = excluded.brand,
                item_number = excluded.item_number,
                description = excluded.description,
                scale = excluded.scale,
                price = excluded.price,
                currency = excluded.currency"
        )
        .bind(&entity.id)
        .bind(&entity.brand)
        .bind(&entity.item_number)
        .bind(&entity.description)
        .bind(&entity.scale)
        .bind(&entity.price)
        .bind(&entity.currency)
        .bind(&entity.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }

    async fn find_all(&self, criteria: CatalogCriteria) -> Result<Vec<CatalogItem>, RepositoryError> {
        // Implement query with filters
        todo!()
    }

    async fn delete(&self, id: &CatalogItemId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM catalog_items WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(())
    }
}
```

### Database Entities (sqlx)

```rust
// infrastructure/entities.rs
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct CatalogItemEntity {
    pub id: String,
    pub brand: String,
    pub item_number: String,
    pub description: String,
    pub scale: String,
    pub price: Option<f64>,
    pub currency: Option<String>,
    pub created_at: String,
}

impl From<CatalogItem> for CatalogItemEntity {
    fn from(item: CatalogItem) -> Self {
        Self {
            id: item.id().to_string(),
            brand: item.brand().to_string(),
            item_number: item.item_number().value().to_string(),
            description: item.description().to_string(),
            scale: item.scale().to_string(),
            price: item.price().map(|p| p.amount()),
            currency: item.price().map(|p| p.currency().to_string()),
            created_at: item.created_at().to_rfc3339(),
        }
    }
}

impl TryFrom<CatalogItemEntity> for CatalogItem {
    type Error = RepositoryError;

    fn try_from(entity: CatalogItemEntity) -> Result<Self, Self::Error> {
        // Convert entity to domain model
        // Includes validation
        todo!()
    }
}
```

### Tauri Commands (Interface Layer)

Commands live in `<context>/interface/`, take the shared `AppState`, and return `CommandError`.
`src-tauri/tests/architecture` fails commands placed in other layers or missing tracing.

```rust
// interface/command_handlers.rs
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_sellers(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SellerView>, CommandError> {
    get_sellers_inner(&state).await
}

pub async fn get_sellers_inner(state: &AppState) -> Result<Vec<SellerView>, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    let sellers = GetSellers::execute(&mut unit_of_work).await?;
    unit_of_work.commit().await?;
    Ok(sellers)
}
```

See ADR 0008 for argument and input naming, and ADR 0012 for tracing.

## Frontend Architecture

Follow `docs/frontend-architecture.md` for feature structure, state classes, and the
boundary around the generated bindings. Features live in `src/lib/features/<feature>/`.

## Bounded Contexts

### Identifying Bounded Contexts

- Group related domain concepts
- Each context has its own ubiquitous language
- Contexts communicate through well-defined interfaces
- Example contexts: Catalog, Inventory, Collection, Dashboard

### Context Mapping

```text
src-tauri/src/core/               // Shared domain types, errors and infrastructure
src-tauri/src/catalog/            // Railway models, manufacturers, railway companies
src-tauri/src/collecting/         // User collections
src-tauri/src/tracks_inventory/   // Track inventory
src-tauri/src/dashboard/          // Summary views
```

### Anti-Corruption Layer

When integrating with external systems, use an anti-corruption layer.

```rust
// infrastructure/external/scalemates_adapter.rs
pub struct ScalematesAdapter {
    client: reqwest::Client,
}

impl ScalematesAdapter {
    /// Fetches item from external API and converts to domain model.
    pub async fn fetch_item(&self, item_number: &str) -> Result<CatalogItem, AdapterError> {
        let response = self.client
            .get(format!("https://api.scalemates.com/items/{}", item_number))
            .send()
            .await?;

        let external_item: ScalematesItemDto = response.json().await?;

        // Convert external model to domain model (anti-corruption)
        self.to_domain_model(external_item)
    }

    fn to_domain_model(&self, dto: ScalematesItemDto) -> Result<CatalogItem, AdapterError> {
        // Map external structure to domain model
        // Validate and enforce domain rules
        todo!()
    }
}
```

## Best Practices

### Do's

- **Dependency Rule**: Dependencies point inward
- **Domain Purity**: Keep domain layer free of framework code
- **Rich Domain Models**: Put behavior in domain entities
- **Validation**: Validate at domain layer (value objects, entity methods)
- **Interfaces**: Define repository/service interfaces in domain
- **Use Cases**: One use case per application operation
- **Immutability**: Value objects are immutable
- **Ubiquitous Language**: Use domain terminology in code

### Don'ts

- **Don't** put business logic in Tauri commands
- **Don't** let domain depend on infrastructure
- **Don't** use database entities in domain layer
- **Don't** expose domain entities directly to UI
- **Don't** mix concerns across layers
- **Don't** create anemic domain models (just getters/setters)
- **Don't** skip validation in domain layer
- **Don't** use technical terms when domain terms exist

## Testing Strategy

### Domain Layer

- Unit test entities, value objects, domain services
- No mocks needed (pure business logic)
- Test invariants and business rules

### Application Layer

- Test use cases with mocked repositories
- Verify orchestration logic
- Test error handling

### Infrastructure Layer

- Integration tests with real database (test database)
- Test repository implementations
- Test Tauri command mapping

## Resources

- [Clean Architecture (Robert C. Martin)](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)
- [Domain-Driven Design (Eric Evans)](https://www.domainlanguage.com/ddd/)
- [Rust DDD Example](https://github.com/valignatev/ddd-rust)
