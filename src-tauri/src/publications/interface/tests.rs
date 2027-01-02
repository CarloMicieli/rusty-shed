//! Exercises the publication commands against a real database.

use super::command_args::*;
use super::command_handlers::*;
use super::query_handlers::*;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::{Language, LocalizedField, LocalizedText};
use crate::core::infrastructure::error::CommandError;
use crate::media::domain::ImageKind;
use crate::media::interface::command_handlers::{
    UploadImageBytesArgs, get_image_inner, upload_image_bytes_inner,
};
use crate::publications::application::PurchasePublicationUseCase;
use crate::publications::domain::{
    MagazineSeriesView, Ownership, PublicationDetails, PublicationId, PublicationPeriod,
    PublicationPurchase, PublicationStatus, PublicationView,
};
use crate::sellers::domain::seller_id::SellerId;
use crate::state::AppState;
use pretty_assertions::assert_eq;
use pretty_assertions::assert_ne;
use sqlx::SqlitePool;

fn text(lang: Language, value: &str) -> LocalizedField {
    LocalizedField {
        lang,
        value: value.to_string(),
    }
}

fn book(title: &str, isbn: Option<&str>) -> PublicationArgs {
    PublicationArgs {
        language: "en".to_string(),
        pages: Some(192),
        cover_price: Some(MonetaryAmount::new(2_500, Currency::GBP)),
        descriptions: LocalizedText::in_language(Language::English, "From Rocket to Mallard"),
        details: PublicationDetailsArgs::Book(BookArgs {
            title: title.to_string(),
            authors: vec!["Zoe Smith".to_string(), "Adam Brown".to_string()],
            publisher: "Ian Allan".to_string(),
            isbn: isbn.map(str::to_string),
            edition: Some("2nd".to_string()),
            publication_year: Some(1998),
        }),
    }
}

fn issue(series: &str, number: &str, year: i32) -> PublicationArgs {
    PublicationArgs {
        language: "en".to_string(),
        pages: None,
        cover_price: None,
        descriptions: LocalizedText::default(),
        details: PublicationDetailsArgs::Magazine(MagazineIssueArgs {
            series_name: series.to_string(),
            publisher: None,
            number: number.to_string(),
            period: PublicationPeriod::MonthRange {
                year,
                start: 7,
                end: 8,
            },
        }),
    }
}

fn wanted() -> Option<Ownership> {
    Some(Ownership {
        status: PublicationStatus::Wanted,
        acquired_at: None,
        notes: Some("Ask at the fair".to_string()),
    })
}

async fn add(
    state: &AppState,
    publication: PublicationArgs,
    ownership: Option<Ownership>,
) -> Result<PublicationId, CommandError> {
    let args = CreatePublicationArgs {
        publication,
        ownership,
        purchase: None,
    };
    create_publication_inner(state, args).await
}

async fn find(state: &AppState, id: &PublicationId) -> PublicationView {
    find_in(state, id, Language::English).await
}

async fn find_in(state: &AppState, id: &PublicationId, lang: Language) -> PublicationView {
    get_publications_inner(state, lang)
        .await
        .unwrap()
        .into_iter()
        .find(|view| view.publication.id == *id)
        .expect("publication")
}

async fn series(state: &AppState) -> Vec<MagazineSeriesView> {
    get_magazine_series_inner(state).await.unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_keep_every_attribute(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let book_id = add(&state, book("Steam", Some("0-306-40615-2")), wanted())
        .await
        .unwrap();
    let issue_id = add(&state, issue("Railway Modeller", "125", 2025), None)
        .await
        .unwrap();
    assert_eq!(
        issue_id.as_ref(),
        "trn:publication:railway-modeller-issue-125"
    );

    let view = find(&state, &book_id).await;
    assert_eq!(view.ownership, wanted());
    assert_eq!(view.publication.pages, Some(192));
    assert_eq!(
        view.publication.cover_price,
        Some(MonetaryAmount::new(2_500, Currency::GBP))
    );
    assert_eq!(
        view.description,
        Some(text(Language::English, "From Rocket to Mallard"))
    );
    // The cover price is not what was paid
    assert_eq!(view.purchase, None);
    let PublicationDetails::Book(book) = view.publication.details else {
        panic!("not a book");
    };
    assert_eq!(book.title, "Steam");
    assert_eq!(book.authors, ["Zoe Smith", "Adam Brown"]);
    assert_eq!(book.isbn.unwrap().as_ref(), "9780306406157");
    assert_eq!(book.edition.as_deref(), Some("2nd"));
    assert_eq!(book.publication_year, Some(1998));

    let view = find(&state, &issue_id).await;
    assert_eq!(view.ownership, None);
    assert_eq!(view.publication.cover_price, None);
    assert_eq!(view.description, None);
    let PublicationDetails::Magazine(issue) = view.publication.details else {
        panic!("not an issue");
    };
    assert_eq!(issue.series.name, "Railway Modeller");
    assert_eq!(
        issue.period,
        PublicationPeriod::MonthRange {
            year: 2025,
            start: 7,
            end: 8
        }
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_keep_identity_and_metadata_when_acquired(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let id = add(&state, issue("Railway Modeller", "125", 2025), wanted())
        .await
        .unwrap();
    let before = find(&state, &id).await;

    let owned = Some(Ownership {
        status: PublicationStatus::Owned,
        acquired_at: "2026-01-31".parse().ok(),
        notes: None,
    });
    for ownership in [owned, None] {
        let args = SetPublicationOwnershipArgs {
            id: id.clone(),
            ownership: ownership.clone(),
        };
        set_publication_ownership_inner(&state, args).await.unwrap();
        let after = find(&state, &id).await;
        assert_eq!(after.publication, before.publication);
        assert_eq!(after.ownership, ownership);
    }

    let unknown = SetPublicationOwnershipArgs {
        id: PublicationId::try_from("trn:publication:unknown").unwrap(),
        ownership: wanted(),
    };
    let result = set_publication_ownership_inner(&state, unknown).await;
    assert!(matches!(result, Err(CommandError::NotFound { .. })));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_change_metadata_but_not_id_type_or_ownership(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let id = add(&state, issue("Modeller", "1", 2025), wanted())
        .await
        .unwrap();

    update_publication_inner(&state, id.clone(), issue("Bahn", "2", 2024))
        .await
        .unwrap();

    let view = find(&state, &id).await;
    assert_eq!(view.ownership, wanted());
    let PublicationDetails::Magazine(changed) = view.publication.details else {
        panic!("not an issue");
    };
    assert_eq!(
        (changed.number.as_str(), changed.period.year()),
        ("2", 2024)
    );
    // The former magazine had no other issue
    let names: Vec<String> = series(&state).await.into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["Bahn"]);

    let result = update_publication_inner(&state, id, book("Steam", None)).await;
    assert!(matches!(result, Err(CommandError::BusinessRule { .. })));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_edit_the_description_in_every_language(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let texts = |en: Option<&str>, it: Option<&str>, de: Option<&str>| LocalizedText {
        en: en.map(str::to_string),
        it: it.map(str::to_string),
        de: de.map(str::to_string),
        fr: None,
    };
    let describe = |descriptions| PublicationArgs {
        descriptions,
        ..book("Steam", None)
    };
    let added = texts(Some("Engines"), Some(" Le vaporiere\n"), Some(" "));
    let id = add(&state, describe(added), None).await.unwrap();

    let english = text(Language::English, "Engines");
    let italian = text(Language::Italian, "Le vaporiere");
    for (lang, expected) in [
        (Language::English, &english),
        (Language::Italian, &italian),
        (Language::German, &english),
    ] {
        let found = find_in(&state, &id, lang).await;
        assert_eq!(found.description.as_ref(), Some(expected));
        assert_eq!(
            found.descriptions,
            texts(Some("Engines"), Some("Le vaporiere"), None)
        );
    }

    // One save adds, changes and removes
    let edited = texts(Some(" "), Some("Locomotive"), Some("Dampfloks"));
    update_publication_inner(&state, id.clone(), describe(edited))
        .await
        .unwrap();
    let view = find(&state, &id).await;
    assert_eq!(
        view.descriptions,
        texts(None, Some("Locomotive"), Some("Dampfloks"))
    );
    assert_eq!(view.description, Some(text(Language::German, "Dampfloks")));

    // Clears more than one language
    update_publication_inner(&state, id.clone(), describe(texts(None, Some(""), None)))
        .await
        .unwrap();
    let view = find(&state, &id).await;
    assert_eq!(view.descriptions, LocalizedText::default());
    assert_eq!(view.description, None);
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_change_and_remove_the_cover_price(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let id = add(&state, book("Steam", None), None).await.unwrap();
    let priced = |cover_price| PublicationArgs {
        cover_price,
        ..book("Steam", None)
    };

    for price in [Some(MonetaryAmount::new(900, Currency::EUR)), None] {
        update_publication_inner(&state, id.clone(), priced(price.clone()))
            .await
            .unwrap();
        assert_eq!(find(&state, &id).await.publication.cover_price, price);
    }

    let free = priced(Some(MonetaryAmount::new(0, Currency::EUR)));
    let result = update_publication_inner(&state, id, free).await;
    assert!(matches!(result, Err(CommandError::ValidationError { .. })));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_change_and_remove_the_year_of_a_book(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let id = add(&state, book("Steam", None), None).await.unwrap();

    for year in [Some(2001), None] {
        let mut changed = book("Steam", None);
        if let PublicationDetailsArgs::Book(book) = &mut changed.details {
            book.publication_year = year;
        }
        update_publication_inner(&state, id.clone(), changed)
            .await
            .unwrap();
        let PublicationDetails::Book(book) = find(&state, &id).await.publication.details else {
            panic!("not a book");
        };
        assert_eq!(book.publication_year, year);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_reject_duplicates(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let first = add(&state, book("Steam", Some("9780306406157")), None)
        .await
        .unwrap();
    add(&state, issue("Modeller", "1a", 2025), None)
        .await
        .unwrap();

    for duplicate in [
        book("Other", Some("0306406152")),
        issue(" MODELLER ", "1A", 2025),
    ] {
        let result = add(&state, duplicate, None).await;
        assert!(matches!(result, Err(CommandError::Conflict { .. })));
    }

    // Another edition, the same number of another year, and the book itself
    let second = add(&state, book("Steam", None), None).await.unwrap();
    assert_ne!(first, second);
    add(&state, issue("Modeller", "1a", 2026), None)
        .await
        .unwrap();
    update_publication_inner(&state, first, book("Steam", Some("9780306406157")))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_find_missing_issues_and_rename_magazines(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    for (name, number) in [("Modeller", "100"), ("modeller", "102"), ("Bahn", "7")] {
        add(&state, issue(name, number, 2025), None).await.unwrap();
    }

    let found = series(&state).await;
    let summary: Vec<_> = found
        .iter()
        .map(|s| {
            let gaps: Vec<_> = s.missing.iter().map(|gap| (gap.from, gap.to)).collect();
            (s.name.as_str(), gaps)
        })
        .collect();
    assert_eq!(summary, [("Bahn", vec![]), ("Modeller", vec![(101, 101)])]);

    let rename = |new_name: &str| RenameMagazineSeriesArgs {
        id: found[0].id.clone(),
        new_name: new_name.to_string(),
    };
    let result = rename_magazine_series_inner(&state, rename("MODELLER")).await;
    assert!(matches!(result, Err(CommandError::Conflict { .. })));
    // Only the case changes
    rename_magazine_series_inner(&state, rename("BAHN"))
        .await
        .unwrap();
    assert_eq!(series(&state).await[0].name, "BAHN");
}

/// The magazine publisher that each issue shows, by id.
async fn publishers(state: &AppState) -> Vec<Option<String>> {
    get_publications_inner(state, Language::English)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|view| match view.publication.details {
            PublicationDetails::Magazine(issue) => Some(issue.series.publisher),
            PublicationDetails::Book(_) => None,
        })
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_share_the_publisher_of_a_magazine_among_its_issues(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let published = |number, publisher: Option<&str>| {
        let mut args = issue("Modeller", number, 2025);
        if let PublicationDetailsArgs::Magazine(issue) = &mut args.details {
            issue.publisher = publisher.map(str::to_string);
        }
        args
    };
    let first = add(&state, published("1", None), None).await.unwrap();
    assert_eq!(publishers(&state).await, [None]);

    let peco = Some("Peco".to_string());
    add(&state, published("2", Some(" Peco ")), None)
        .await
        .unwrap();
    assert_eq!(publishers(&state).await, [peco.clone(), peco.clone()]);
    assert_eq!(series(&state).await[0].publisher, peco);

    // A new name leaves it alone
    let rename = RenameMagazineSeriesArgs {
        id: series(&state).await[0].id.clone(),
        new_name: "MODELLER".to_string(),
    };
    rename_magazine_series_inner(&state, rename).await.unwrap();
    assert_eq!(publishers(&state).await, [peco.clone(), peco.clone()]);

    // Nothing changes when the issue is refused
    let duplicate = add(&state, published("2", Some("Other")), None).await;
    assert!(matches!(duplicate, Err(CommandError::Conflict { .. })));
    assert_eq!(publishers(&state).await, [peco.clone(), peco]);

    update_publication_inner(&state, first, published("1", Some(" ")))
        .await
        .unwrap();
    assert_eq!(publishers(&state).await, [None, None]);
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_delete_everything_about_a_publication(pool: SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let state = AppState::for_test_with(pool.clone(), dir.path().to_path_buf());
    for publication in [book("Steam", None), issue("Modeller", "1", 2025)] {
        let id = add(&state, publication, wanted()).await.unwrap();
        buy(&state, &id, purchase(1_500)).await.unwrap();
        let image = ImageKind::Publication(id.clone());
        let cover = UploadImageBytesArgs {
            image: image.clone(),
            file_name: "cover.jpg".to_string(),
            file_data: crate::media::test_images::jpeg(),
        };
        upload_image_bytes_inner(&state, cover).await.unwrap();

        let stored = get_image_inner(&state, image.clone()).await.unwrap();
        assert!(stored.is_some());

        // The purchase has to go first
        let refused = delete_publication_inner(&state, id.clone()).await;
        assert!(matches!(
            refused,
            Err(CommandError::Conflict {
                reason: RefusalReason::InUse,
                ..
            })
        ));
        assert!(find(&state, &id).await.purchase.is_some());
        let stored = get_image_inner(&state, image.clone()).await.unwrap();
        assert!(stored.is_some());
        correct(&state, &id, None).await.unwrap();

        delete_publication_inner(&state, id.clone()).await.unwrap();

        assert_eq!(get_image_inner(&state, image).await.unwrap(), None);
        let result = delete_publication_inner(&state, id).await;
        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(1) FROM publications) + (SELECT COUNT(1) FROM books) \
              + (SELECT COUNT(1) FROM book_authors) + (SELECT COUNT(1) FROM magazine_issues) \
              + (SELECT COUNT(1) FROM magazine_series) \
              + (SELECT COUNT(1) FROM user_publications) \
              + (SELECT COUNT(1) FROM publication_translations) \
              + (SELECT COUNT(1) FROM publication_purchases)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(left, 0);
}

fn purchase(amount: i64) -> PublicationPurchase {
    PublicationPurchase {
        price: MonetaryAmount::new(amount, Currency::EUR),
        seller_id: None,
        purchase_date: "2026-01-31".parse().unwrap(),
    }
}

async fn buy(
    state: &AppState,
    id: &PublicationId,
    purchase: PublicationPurchase,
) -> Result<(), DomainError> {
    let mut unit_of_work = state.unit_of_work().await.unwrap();
    PurchasePublicationUseCase::execute(&mut unit_of_work, id, purchase).await?;
    unit_of_work.commit().await.unwrap();
    Ok(())
}

async fn correct(
    state: &AppState,
    id: &PublicationId,
    purchase: Option<PublicationPurchase>,
) -> Result<(), CommandError> {
    let id = id.clone();
    set_publication_purchase_inner(state, SetPublicationPurchaseArgs { id, purchase }).await
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_own_what_is_bought(pool: SqlitePool) {
    sqlx::query("INSERT INTO sellers (id, name, type) VALUES ('trn:seller:shop', 'Shop', 'SHOP')")
        .execute(&pool)
        .await
        .unwrap();
    let state = AppState::for_test(pool);
    let id = add(&state, book("Steam", None), wanted()).await.unwrap();
    let bought = PublicationPurchase {
        seller_id: SellerId::try_from("trn:seller:shop").ok(),
        ..purchase(1_500)
    };

    buy(&state, &id, bought.clone()).await.unwrap();

    let view = find(&state, &id).await;
    let ownership = view.ownership.expect("owned");
    assert_eq!(ownership.status, PublicationStatus::Owned);
    assert_eq!(ownership.acquired_at, Some(bought.purchase_date));
    assert_eq!(ownership.notes.as_deref(), Some("Ask at the fair"));
    let found = view.purchase.expect("purchase");
    assert_eq!(found.price, bought.price);
    assert_eq!(found.seller_id, bought.seller_id);
    assert_eq!(found.seller_name.as_deref(), Some("Shop"));

    // It is bought once
    let again = buy(&state, &id, purchase(900)).await;
    assert!(matches!(again, Err(DomainError::Conflict { .. })));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_keep_the_acquisition_date_of_an_owned_publication(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let owned = Ownership {
        status: PublicationStatus::Owned,
        acquired_at: "2020-05-01".parse().ok(),
        notes: None,
    };
    let id = add(&state, book("Steam", None), Some(owned.clone()))
        .await
        .unwrap();

    buy(&state, &id, purchase(1_500)).await.unwrap();

    assert_eq!(find(&state, &id).await.ownership, Some(owned));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_add_a_publication_with_its_purchase(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let args = |ownership, amount| CreatePublicationArgs {
        publication: book("Steam", None),
        ownership,
        purchase: Some(purchase(amount)),
    };
    let owned = Some(Ownership {
        status: PublicationStatus::Owned,
        acquired_at: None,
        notes: None,
    });

    for refused in [args(wanted(), 1_500), args(owned.clone(), 0)] {
        assert!(create_publication_inner(&state, refused).await.is_err());
    }
    assert_eq!(
        get_publications_inner(&state, Language::English)
            .await
            .unwrap()
            .len(),
        0
    );

    let id = create_publication_inner(&state, args(owned, 1_500))
        .await
        .unwrap();
    let saved = find(&state, &id).await.purchase.expect("purchase");
    assert_eq!(saved.price, purchase(1_500).price);
    assert_eq!(saved.purchase_date, purchase(1_500).purchase_date);
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_correct_and_remove_a_purchase(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let id = add(&state, book("Steam", None), wanted()).await.unwrap();

    let not_owned = correct(&state, &id, Some(purchase(900))).await;
    assert!(matches!(not_owned, Err(CommandError::BusinessRule { .. })));

    buy(&state, &id, purchase(1_500)).await.unwrap();
    correct(&state, &id, Some(purchase(900))).await.unwrap();
    let price = find(&state, &id).await.purchase.expect("purchase").price;
    assert_eq!(price.amount, 900);
    assert!(correct(&state, &id, Some(purchase(0))).await.is_err());

    correct(&state, &id, None).await.unwrap();
    let view = find(&state, &id).await;
    assert_eq!(view.purchase, None);
    assert!(view.ownership.is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_remove_the_purchase_with_the_ownership(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    for ownership in [wanted(), None] {
        let id = add(&state, book("Steam", None), None).await.unwrap();
        buy(&state, &id, purchase(1_500)).await.unwrap();
        // Changing the notes keeps it
        let owned = Ownership {
            status: PublicationStatus::Owned,
            acquired_at: None,
            notes: Some("Signed".to_string()),
        };
        for (ownership, is_kept) in [(Some(owned), true), (ownership, false)] {
            let args = SetPublicationOwnershipArgs {
                id: id.clone(),
                ownership,
            };
            set_publication_ownership_inner(&state, args).await.unwrap();
            assert_eq!(find(&state, &id).await.purchase.is_some(), is_kept);
        }
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_refuse_a_purchase_in_the_future(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    let id = add(&state, book("Steam", None), None).await.unwrap();
    buy(&state, &id, purchase(1_500)).await.unwrap();
    let future = PublicationPurchase {
        purchase_date: "2099-12-31".parse().unwrap(),
        ..purchase(900)
    };

    let result = correct(&state, &id, Some(future)).await;

    assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    let found = find(&state, &id).await.purchase.expect("purchase");
    assert_eq!(found.purchase_date, purchase(1_500).purchase_date);
}
