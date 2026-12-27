//! Use cases and application state, independent of HTTP.

use std::sync::{Mutex, MutexGuard, PoisonError};

pub mod auth;
pub mod events;
pub mod files;
mod ledger;
pub mod presence;
pub mod storage;
pub mod transfers;

/// Critical sections never leave data half-written, so a panic elsewhere must
/// not disable the server.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
