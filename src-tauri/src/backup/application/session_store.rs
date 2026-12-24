use crate::backup::domain::{ImportSession, ImportState};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Why the store refused to start an import or to remove a session.
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportSessionError {
    #[error("Session not found")]
    NotFound,
    #[error("Another import is already in progress")]
    ImportInProgress,
    #[error("The import is running and can't be cancelled")]
    SessionImporting,
}

/// Thread-safe in-process store for active import sessions.
///
/// Backed by a `std::sync::Mutex`, because a [`RunningImport`] has to update its session
/// when it is dropped, where nothing can be awaited. The lock is only held for short map
/// operations, never across an await, and a poisoned lock is recovered.
pub struct ImportSessionStore {
    sessions: Mutex<HashMap<String, ImportSession>>,
}

impl ImportSessionStore {
    /// Create an empty session store.
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, ImportSession>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Insert a session, keyed by its ID.
    pub async fn insert(&self, session: ImportSession) {
        self.lock().insert(session.id.clone(), session);
    }

    /// Retrieve a clone of the session with the given ID.
    pub async fn get(&self, session_id: &str) -> Option<ImportSession> {
        self.lock().get(session_id).cloned()
    }

    /// Apply a mutation to the session with the given ID.
    /// Does nothing if the session is not found.
    pub async fn update(&self, session_id: &str, f: impl FnOnce(&mut ImportSession)) {
        if let Some(session) = self.lock().get_mut(session_id) {
            f(session);
        }
    }

    /// Remove and return the session with the given ID.
    ///
    /// A session that is importing stays: without it, nothing would tell that an import is running.
    pub async fn remove(&self, session_id: &str) -> Result<ImportSession, ImportSessionError> {
        let mut sessions = self.lock();
        if sessions
            .get(session_id)
            .is_some_and(|session| session.state == ImportState::Importing)
        {
            return Err(ImportSessionError::SessionImporting);
        }
        sessions
            .remove(session_id)
            .ok_or(ImportSessionError::NotFound)
    }

    /// Mark the session as importing, unless an import is already running.
    ///
    /// The check and the change are one step, so two imports can't both start.
    pub fn begin_import(&self, session_id: &str) -> Result<RunningImport<'_>, ImportSessionError> {
        let mut sessions = self.lock();
        if sessions
            .values()
            .any(|session| session.state == ImportState::Importing)
        {
            return Err(ImportSessionError::ImportInProgress);
        }
        let session = sessions
            .get_mut(session_id)
            .ok_or(ImportSessionError::NotFound)?;
        session.transition(ImportState::Importing);
        // Set when an earlier attempt ended
        session.completed_at = None;
        Ok(RunningImport {
            store: self,
            session: session.clone(),
            outcome: ImportState::Failed {
                reason: "The import was interrupted".to_string(),
            },
        })
    }

    /// Return `true` if any session satisfies the predicate.
    pub async fn any<F>(&self, predicate: F) -> bool
    where
        F: Fn(&ImportSession) -> bool,
    {
        self.lock().values().any(predicate)
    }
}

/// An import that is running. Its session leaves the `Importing` state when this is dropped,
/// so also after an early return, a panic or a cancelled future.
#[must_use = "the import ends when this is dropped"]
pub struct RunningImport<'a> {
    store: &'a ImportSessionStore,
    session: ImportSession,
    outcome: ImportState,
}

impl RunningImport<'_> {
    /// The session as it was when the import started.
    pub fn session(&self) -> &ImportSession {
        &self.session
    }

    /// End the import successfully.
    pub fn complete(mut self) {
        self.outcome = ImportState::Completed;
    }

    /// End the import with an error.
    pub fn fail(mut self, reason: String) {
        self.outcome = ImportState::Failed { reason };
    }
}

impl Drop for RunningImport<'_> {
    fn drop(&mut self) {
        if let Some(session) = self.store.lock().get_mut(&self.session.id) {
            session.transition(self.outcome.clone());
        }
    }
}

impl Default for ImportSessionStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::domain::ArchiveFormat;
    use pretty_assertions::assert_eq;
    use std::path::PathBuf;
    use std::sync::Arc;

    async fn store_with_session() -> (ImportSessionStore, String) {
        let store = ImportSessionStore::new();
        let session = ImportSession::new(PathBuf::from("/tmp/import.zip"), ArchiveFormat::Zip);
        let session_id = session.id.clone();
        store.insert(session).await;
        (store, session_id)
    }

    async fn state_of(store: &ImportSessionStore, session_id: &str) -> ImportState {
        store
            .get(session_id)
            .await
            .expect("session should exist")
            .state
    }

    #[tokio::test]
    async fn it_should_insert_get_update_and_remove_a_session() {
        let store = ImportSessionStore::new();
        let mut session = ImportSession::new(PathBuf::from("/tmp/import.zip"), ArchiveFormat::Zip);
        let session_id = session.id.clone();
        session.transition(ImportState::Analyzed);

        store.insert(session.clone()).await;

        let loaded = store.get(&session_id).await;
        assert!(loaded.is_some());
        assert!(matches!(
            loaded.expect("session should exist").state,
            ImportState::Analyzed
        ));

        store
            .update(&session_id, |s| s.transition(ImportState::Completed))
            .await;

        let updated = store
            .get(&session_id)
            .await
            .expect("session should still exist");
        assert!(matches!(updated.state, ImportState::Completed));

        let removed = store.remove(&session_id).await;
        assert!(removed.is_ok());
        assert!(store.get(&session_id).await.is_none());
    }

    #[tokio::test]
    async fn it_should_return_true_from_any_only_when_the_predicate_matches() {
        let store = ImportSessionStore::new();
        let session = ImportSession::new(PathBuf::from("/tmp/import.tar.gz"), ArchiveFormat::TarGz);
        let session_id = session.id.clone();
        store.insert(session).await;

        let has_importing = store
            .any(|s| matches!(s.state, ImportState::Importing))
            .await;
        assert!(!has_importing);

        store
            .update(&session_id, |s| s.transition(ImportState::Importing))
            .await;
        let has_importing = store
            .any(|s| matches!(s.state, ImportState::Importing))
            .await;
        assert!(has_importing);
    }

    #[tokio::test]
    async fn it_should_allow_one_import_at_a_time() {
        let (store, first) = store_with_session().await;
        let other = ImportSession::new(PathBuf::from("/tmp/other.zip"), ArchiveFormat::Zip);
        let second = other.id.clone();
        store.insert(other).await;

        let running = store.begin_import(&first).expect("import should start");
        assert_eq!(state_of(&store, &first).await, ImportState::Importing);
        for id in [&first, &second] {
            assert_eq!(
                store.begin_import(id).err(),
                Some(ImportSessionError::ImportInProgress)
            );
        }

        running.complete();
        assert_eq!(state_of(&store, &first).await, ImportState::Completed);
        assert!(store.begin_import(&second).is_ok());
    }

    #[tokio::test]
    async fn it_should_let_a_failed_import_start_again() {
        let (store, id) = store_with_session().await;

        store
            .begin_import(&id)
            .expect("import should start")
            .fail("disk full".to_string());
        assert_eq!(
            state_of(&store, &id).await,
            ImportState::Failed {
                reason: "disk full".to_string()
            }
        );

        let retry = store.begin_import(&id).expect("retry should start");
        assert!(retry.session().completed_at.is_none());
    }

    #[tokio::test]
    async fn it_should_fail_an_import_that_panics() {
        let (store, id) = store_with_session().await;
        let store = Arc::new(store);

        let (task_store, task_id) = (store.clone(), id.clone());
        let task = tokio::spawn(async move {
            let _running = task_store.begin_import(&task_id);
            panic!("import panics");
        });

        assert!(task.await.is_err());
        assert!(matches!(
            state_of(&store, &id).await,
            ImportState::Failed { .. }
        ));
    }

    #[tokio::test]
    async fn it_should_not_remove_a_session_that_is_importing() {
        let (store, id) = store_with_session().await;
        let running = store.begin_import(&id).expect("import should start");

        assert_eq!(
            store.remove(&id).await.err(),
            Some(ImportSessionError::SessionImporting)
        );

        running.complete();
        assert!(store.remove(&id).await.is_ok());
        assert_eq!(
            store.remove(&id).await.err(),
            Some(ImportSessionError::NotFound)
        );
    }
}
