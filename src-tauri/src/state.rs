//! Shared application state, owned by Tauri and handed to every command.

use autotidy_core::config::ConfigStore;
use autotidy_core::engine::EngineHandle;
use std::sync::{Mutex, MutexGuard, TryLockError};

pub struct AppState {
    pub store: ConfigStore,
    /// `None` until monitoring is started. 1.5.0 booted into a stopped state
    /// and required an explicit Start, which is preserved: an organiser that
    /// begins moving files the instant it launches is a bad surprise.
    pub engine: Mutex<Option<EngineHandle>>,
    /// Held while files are being moved back. Undo commands run off the main
    /// thread, so nothing else stops two of them from overlapping.
    undo: Mutex<()>,
}

impl AppState {
    pub fn new(store: ConfigStore) -> Self {
        Self {
            store,
            engine: Mutex::new(None),
            undo: Mutex::new(()),
        }
    }

    /// Claim the right to undo. A second caller is refused, not queued.
    pub fn begin_undo(&self) -> Result<MutexGuard<'_, ()>, String> {
        match self.undo.try_lock() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => {
                Err("another undo is still running; try again when it finishes".to_string())
            }
        }
    }

    /// Block until no undo is running, so quitting cannot cut a move in half.
    pub fn wait_for_undo(&self) -> MutexGuard<'_, ()> {
        self.undo
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
