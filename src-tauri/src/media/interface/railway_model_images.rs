//! Commands for the images of railway models: each can have several, and one stands for it.

use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::infrastructure::error::CommandError;
use crate::media::application::{
    DeleteRailwayModelImage, FoundRailwayModelImage, GetRailwayModelImages, ImageSource,
    RecordRailwayModelImage, SetPreferredRailwayModelImage, StoreRailwayModelImage,
};
use crate::media::domain::{RailwayModelImageId, StoredImage};
use crate::media::interface::command_handlers::map_error;
use crate::state::AppState;
use garde::Validate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelImageView {
    pub id: RailwayModelImageId,
    /// Absolute path of the file
    pub path: String,
    /// Whether it stands for the model in lists: the one the user chose, or else the first
    pub is_preferred: bool,
}

impl From<FoundRailwayModelImage> for RailwayModelImageView {
    fn from(image: FoundRailwayModelImage) -> Self {
        Self {
            id: image.id,
            path: image.path.to_string_lossy().into_owned(),
            is_preferred: image.is_preferred,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AddRailwayModelImageArgs {
    #[garde(skip)]
    pub model_id: RailwayModelId,

    /// The original name of the file, only for the log
    #[garde(length(min = 1))]
    pub file_name: String,

    #[garde(length(min = 1))]
    pub file_data: Vec<u8>,
}

/// One of the images of a railway model
#[derive(Debug, Clone, Deserialize, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelImageArgs {
    pub model_id: RailwayModelId,
    pub image_id: RailwayModelImageId,
}

pub async fn get_railway_model_images_inner(
    state: &AppState,
    model_id: RailwayModelId,
) -> Result<Vec<RailwayModelImageView>, CommandError> {
    let mut session = state.read_session().await?;
    let images = GetRailwayModelImages::execute(&model_id, state.image_storage(), &mut session)
        .await
        .map_err(map_error)?;
    Ok(images.into_iter().map(Into::into).collect())
}

/// The images of a railway model, in order.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_model_images(
    state: tauri::State<'_, AppState>,
    model_id: RailwayModelId,
) -> Result<Vec<RailwayModelImageView>, CommandError> {
    get_railway_model_images_inner(&state, model_id).await
}

pub async fn get_railway_model_image_inner(
    state: &AppState,
    model_id: RailwayModelId,
) -> Result<Option<String>, CommandError> {
    let images = get_railway_model_images_inner(state, model_id).await?;
    let preferred = images.into_iter().find(|image| image.is_preferred);
    Ok(preferred.map(|image| image.path))
}

/// The absolute path of the image that stands for a railway model, if it has any.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_model_image(
    state: tauri::State<'_, AppState>,
    model_id: RailwayModelId,
) -> Result<Option<String>, CommandError> {
    get_railway_model_image_inner(&state, model_id).await
}

async fn record(
    state: &AppState,
    model_id: &RailwayModelId,
    image_id: RailwayModelImageId,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    RecordRailwayModelImage::execute(model_id, image_id, &mut unit_of_work).await?;
    unit_of_work.commit().await
}

/// Removes a file that no record refers to. A failure only wastes space, so it is only logged.
async fn discard_file(state: &AppState, image_id: RailwayModelImageId) {
    let image = StoredImage::RailwayModel(image_id);
    if let Err(err) = state.image_storage().delete(&image).await {
        tracing::warn!("Failed to delete the file of the image {image_id}: {err}");
    }
}

pub async fn add_railway_model_image_inner(
    state: &AppState,
    args: AddRailwayModelImageArgs,
) -> Result<RailwayModelImageId, CommandError> {
    args.validate().map_err(CommandError::from)?;
    let source = ImageSource::Bytes(args.file_data);
    let mut session = state.read_session().await?;
    let stored = StoreRailwayModelImage::execute(
        &args.model_id,
        source,
        state.image_storage(),
        &mut session,
    )
    .await
    .map_err(map_error);
    drop(session);
    let image_id =
        stored.inspect_err(|err| tracing::warn!("Failed to add {}: {err}", args.file_name))?;

    if let Err(error) = record(state, &args.model_id, image_id).await {
        discard_file(state, image_id).await;
        return Err(error);
    }
    Ok(image_id)
}

/// Adds an image to a railway model, after those it has, and returns its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_railway_model_image(
    state: tauri::State<'_, AppState>,
    args: AddRailwayModelImageArgs,
) -> Result<RailwayModelImageId, CommandError> {
    add_railway_model_image_inner(&state, args).await
}

pub async fn set_preferred_railway_model_image_inner(
    state: &AppState,
    args: RailwayModelImageArgs,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    SetPreferredRailwayModelImage::execute(&args.model_id, args.image_id, &mut unit_of_work)
        .await?;
    unit_of_work.commit().await
}

/// Chooses the image that stands for a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_preferred_railway_model_image(
    state: tauri::State<'_, AppState>,
    args: RailwayModelImageArgs,
) -> Result<(), CommandError> {
    set_preferred_railway_model_image_inner(&state, args).await
}

pub async fn delete_railway_model_image_inner(
    state: &AppState,
    args: RailwayModelImageArgs,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteRailwayModelImage::execute(&args.model_id, args.image_id, &mut unit_of_work).await?;
    unit_of_work.commit().await?;
    discard_file(state, args.image_id).await;
    Ok(())
}

/// Deletes an image of a railway model. If it stood for the model, the first of the others does.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_railway_model_image(
    state: tauri::State<'_, AppState>,
    args: RailwayModelImageArgs,
) -> Result<(), CommandError> {
    delete_railway_model_image_inner(&state, args).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::test_images::{jpeg, png};
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;
    use tempfile::TempDir;

    async fn setup(pool: &SqlitePool) -> (TempDir, AppState) {
        for sql in [
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:acme', 'ACME')",
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES ('trn:railway-model:acme:1', 'trn:manufacturer:acme', '1', 'DC', 'H0', 'VI', \
                     'LOCOMOTIVES'), \
                    ('trn:railway-model:acme:2', 'trn:manufacturer:acme', '2', 'DC', 'H0', 'VI', \
                     'LOCOMOTIVES')",
        ] {
            sqlx::query(sql).execute(pool).await.expect("seed");
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let state = AppState::for_test_with(pool.clone(), dir.path().to_path_buf());
        (dir, state)
    }

    fn model(code: &str) -> RailwayModelId {
        RailwayModelId::try_from(format!("trn:railway-model:acme:{code}").as_str())
            .expect("model id")
    }

    fn one_of(code: &str, image_id: RailwayModelImageId) -> RailwayModelImageArgs {
        RailwayModelImageArgs {
            model_id: model(code),
            image_id,
        }
    }

    async fn add(
        state: &AppState,
        code: &str,
        file_data: Vec<u8>,
    ) -> Result<RailwayModelImageId, CommandError> {
        let args = AddRailwayModelImageArgs {
            model_id: model(code),
            file_name: "photo.jpg".to_string(),
            file_data,
        };
        add_railway_model_image_inner(state, args).await
    }

    /// The images of a model, and whether each is the preferred one.
    async fn images(state: &AppState, code: &str) -> Vec<(RailwayModelImageId, bool)> {
        get_railway_model_images_inner(state, model(code))
            .await
            .expect("images")
            .into_iter()
            .map(|image| (image.id, image.is_preferred))
            .collect()
    }

    fn files(dir: &TempDir) -> usize {
        std::fs::read_dir(dir.path().join("models")).map_or(0, Iterator::count)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_several_images_and_prefer_one(pool: SqlitePool) {
        let (dir, state) = setup(&pool).await;
        assert_eq!(images(&state, "1").await, []);
        let first = add(&state, "1", jpeg()).await.expect("first");
        let second = add(&state, "1", png()).await.expect("second");
        let third = add(&state, "1", jpeg()).await.expect("third");
        let other = add(&state, "2", jpeg()).await.expect("other model");
        assert_eq!(files(&dir), 4);
        assert_eq!(
            images(&state, "1").await,
            [(first, true), (second, false), (third, false)]
        );

        for chosen in [third, second] {
            set_preferred_railway_model_image_inner(&state, one_of("1", chosen))
                .await
                .expect("prefer");
        }
        assert_eq!(
            images(&state, "1").await,
            [(first, false), (second, true), (third, false)]
        );
        let path = get_railway_model_image_inner(&state, model("1"))
            .await
            .expect("image")
            .expect("path");
        assert_eq!(std::fs::read(path).unwrap(), png());
        assert_eq!(images(&state, "2").await, [(other, true)]);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_fall_back_to_the_first_image_when_the_preferred_one_goes(pool: SqlitePool) {
        let (dir, state) = setup(&pool).await;
        let first = add(&state, "1", jpeg()).await.expect("first");
        let second = add(&state, "1", jpeg()).await.expect("second");
        let third = add(&state, "1", jpeg()).await.expect("third");
        set_preferred_railway_model_image_inner(&state, one_of("1", third))
            .await
            .expect("prefer");

        for (deleted, left) in [
            (second, vec![(first, false), (third, true)]),
            (third, vec![(first, true)]),
            (first, vec![]),
        ] {
            delete_railway_model_image_inner(&state, one_of("1", deleted))
                .await
                .expect("delete");
            assert_eq!(images(&state, "1").await, left);
            assert_eq!(files(&dir), left.len());
        }
        let path = get_railway_model_image_inner(&state, model("1")).await;
        assert_eq!(path.expect("image"), None);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_touch_the_images_of_another_model(pool: SqlitePool) {
        let (dir, state) = setup(&pool).await;
        let first = add(&state, "1", jpeg()).await.expect("first");
        let second = add(&state, "1", jpeg()).await.expect("second");
        let other = add(&state, "2", jpeg()).await.expect("other");
        set_preferred_railway_model_image_inner(&state, one_of("1", second))
            .await
            .expect("prefer");

        let args = one_of("1", other);
        for result in [
            set_preferred_railway_model_image_inner(&state, args.clone()).await,
            delete_railway_model_image_inner(&state, args).await,
        ] {
            assert!(matches!(result, Err(CommandError::NotFound { .. })));
        }
        // The choice made before is still there
        assert_eq!(images(&state, "1").await, [(first, false), (second, true)]);
        assert_eq!(files(&dir), 3);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_leave_nothing_behind_when_an_image_is_refused(pool: SqlitePool) {
        let (dir, state) = setup(&pool).await;
        let unknown = add(&state, "9", jpeg()).await;
        assert!(matches!(unknown, Err(CommandError::NotFound { .. })));
        let empty = add(&state, "1", vec![]).await;
        assert!(matches!(empty, Err(CommandError::ValidationError { .. })));
        let damaged = add(&state, "1", png()[..40].to_vec()).await;
        assert!(matches!(damaged, Err(CommandError::BusinessRule { .. })));

        // The file is stored, but cannot be recorded
        sqlx::query("DROP TABLE railway_model_images")
            .execute(&pool)
            .await
            .expect("drop");
        assert!(add(&state, "1", jpeg()).await.is_err());
        assert_eq!(files(&dir), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_leave_out_images_without_a_file(pool: SqlitePool) {
        let (dir, state) = setup(&pool).await;
        let first = add(&state, "1", jpeg()).await.expect("first");
        let second = add(&state, "1", jpeg()).await.expect("second");
        std::fs::remove_file(dir.path().join(format!("models/{first}.jpg"))).unwrap();
        assert_eq!(images(&state, "1").await, [(second, true)]);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_allow_one_preferred_image_at_most(pool: SqlitePool) {
        let (_dir, state) = setup(&pool).await;
        add(&state, "1", jpeg()).await.expect("first");
        add(&state, "1", jpeg()).await.expect("second");
        let result = sqlx::query("UPDATE railway_model_images SET is_preferred = 1")
            .execute(&pool)
            .await;
        assert!(result.is_err());
    }
}
