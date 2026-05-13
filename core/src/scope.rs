// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};
use std::ops::Deref;

/// A scope can be explicit (e.g. "track.price" in any manifest) or implicit
/// (e.g. "price" in a track manifest). [DerivedScope] encapsulates both the
/// scope and whether it was explicitly declared in the manifest. We use this
/// information mostly to be able to persist manifest options in the same way
/// the user originally supplied them.
#[derive(Clone, Debug)]
pub struct DerivedScope {
    pub explicit: bool,
    pub scope: Scope
}

// TODO: Release scope? (multitrack or stand-alone track)
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Scope {
    Artist,
    Catalog,
    Multitrack,
    Site,
    Track,
    Universal
}

impl DerivedScope {
    pub fn explicit(scope: Scope) -> DerivedScope {
        DerivedScope {
            explicit: true,
            scope
        }
    }

    pub fn extract(key: &str, local_scope: Scope) -> (&str, DerivedScope) {
        if let Some(key) = key.strip_prefix("artist.") {
            (key, DerivedScope::explicit(Scope::Artist))
        } else if let Some(key) = key.strip_prefix("catalog.") {
            (key, DerivedScope::explicit(Scope::Catalog))
        } else if let Some(key) = key.strip_prefix("multitrack.") {
            (key, DerivedScope::explicit(Scope::Multitrack))
        } else if let Some(key) = key.strip_prefix("site.") {
            (key, DerivedScope::explicit(Scope::Site))
        } else if let Some(key) = key.strip_prefix("track.") {
            (key, DerivedScope::explicit(Scope::Track))
        } else if let Some(key) = key.strip_prefix("*.") {
            (key, DerivedScope::explicit(Scope::Universal))
        } else {
            (key, DerivedScope::implicit(local_scope))
        }
    }

    pub fn implicit(scope: Scope) -> DerivedScope {
        DerivedScope {
            explicit: false,
            scope
        }
    }

    pub fn new(explicit: bool, scope: Scope) -> DerivedScope {
        DerivedScope {
            explicit,
            scope
        }
    }

    pub fn prefix(&self) -> &'static str {
        self.scope.prefix(self.explicit)
    }
}

impl Deref for DerivedScope {
    type Target = Scope;

    fn deref(&self) -> &Scope {
        &self.scope
    }
}

impl Display for DerivedScope {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        if self.explicit {
            self.scope.fmt(formatter)
        } else {
            write!(formatter, "")
        }
    }
}

impl Scope {
    pub fn prefix(&self, explicit: bool) -> &'static str {
        if explicit {
            match self {
                Scope::Artist => "artist.",
                Scope::Catalog => "catalog.",
                Scope::Multitrack => "multitrack.",
                Scope::Site => "site.",
                Scope::Track => "track.",
                Scope::Universal => "*."
            }
        } else {
            ""
        }
    }
}

impl Display for Scope {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let text = match self {
            Scope::Artist => "artist.",
            Scope::Catalog => "catalog.",
            Scope::Multitrack => "multitrack.",
            Scope::Site => "site.",
            Scope::Track => "track.",
            Scope::Universal => "*."
        };

        write!(formatter, "{}", text)
    }
}
