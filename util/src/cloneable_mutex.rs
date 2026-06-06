// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::Deref;
use std::sync::Mutex;

/// Mutex does not implement Clone, so this offers a thin wrapper around Mutex
/// that implements Clone, which locks the mutex and clones the inner value.
#[derive(Debug)]
pub struct CloneableMutex<T>(Mutex<T>);

impl<T> CloneableMutex<T> {
    pub fn new(inner: T) -> CloneableMutex<T> {
        CloneableMutex(Mutex::new(inner))
    }
}

impl<T: Clone> Clone for CloneableMutex<T> {
    fn clone(&self) -> Self {
        CloneableMutex(Mutex::new((*self.lock().unwrap()).clone()))
    }
}

impl<T> Deref for CloneableMutex<T> {
    type Target = Mutex<T>;

    fn deref(&self) -> &Mutex<T> {
        &self.0
    }
}
