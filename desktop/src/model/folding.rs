// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::Folding;

impl Folding {
    pub fn fold(&mut self) {
        *self = match self {
            Folding::Folded => Folding::Folded,
            Folding::Unfolded => Folding::Folded,
            Folding::Unfoldable => Folding::Unfoldable
        }
    }

    pub fn folded(&self) -> bool {
        match self {
            Folding::Folded => true,
            Folding::Unfolded => false,
            Folding::Unfoldable => true
        }
    }

    pub fn toggle(&mut self) {
        *self = match self {
            Folding::Folded => Folding::Unfolded,
            Folding::Unfolded => Folding::Folded,
            Folding::Unfoldable => Folding::Unfoldable
        }
    }
}
