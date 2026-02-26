// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

// TODO: This explores an alternative propagation (inheritance) model to that
// in propagation.rs - when we know what works best with both text-based and
// graphical interface-based implementation we merge both into whatever makes
// most sense then.

use std::fmt::{Display, Formatter};

use crate::{
    Origin,
    Presentation,
    Price
};

#[derive(Clone, Debug)]
pub struct MultitrackPropagation {
    presentation: SitePropagatingProp<Presentation>
}

pub enum Scope {
    Artist,
    Global,
    Multitrack,
    Track
}

#[derive(Clone, Debug)]
pub struct SitePropagatingProp<T> {
    pub artist: Option<SiteTracedValue<T>>,
    pub global: Option<SiteTracedValue<T>>,
    pub multitrack: Option<SiteTracedValue<T>>,
    pub track: Option<SiteTracedValue<T>>
}

#[derive(Clone, Debug)]
pub struct SitePropagatingProps {
    pub multitrack_price: SitePropagatingProp<Price>,
    pub presentation: SitePropagatingProp<Presentation>
}

#[derive(Clone, Debug)]
pub struct SiteTracedValue<T> {
    pub origin: Origin,
    pub value: T
}

impl Scope {
    pub fn extract(mut key: &str) -> (&str, Option<Scope>) {
        let scope;

        if let Some(suffix) = key.strip_prefix("*.") {
            key = suffix;
            scope = Some(Scope::Global);
        } else if let Some(suffix) = key.strip_prefix("artist.") {
            key = suffix;
            scope = Some(Scope::Artist);
        } else if let Some(suffix) = key.strip_prefix("multitrack.") {
            key = suffix;
            scope = Some(Scope::Multitrack);
        } else if let Some(suffix) = key.strip_prefix("track.") {
            key = suffix;
            scope = Some(Scope::Track);
        } else {
            scope = None;
        }

        (key, scope)
    }
}

impl Display for Scope {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let text = match self {
            Scope::Artist => "*.",
            Scope::Global => "artist.",
            Scope::Multitrack => "multitrack.",
            Scope::Track => "track."
        };

        write!(formatter, "{}", text)
    }
}

impl<T> SitePropagatingProp<T> {
    pub fn empty() -> SitePropagatingProp<T> {
        SitePropagatingProp {
            artist: None,
            global: None,
            multitrack: None,
            track: None
        }
    }

    pub fn set(
        &mut self,
        origin: Origin,
        scope: Scope,
        value: T
    ) {
        let traced_value =SiteTracedValue::new(origin, value);

        match scope {
            Scope::Artist => self.artist = Some(traced_value),
            Scope::Global => self.global = Some(traced_value),
            Scope::Multitrack => self.multitrack = Some(traced_value),
            Scope::Track => self.track = Some(traced_value)
        };
    }
}

impl SitePropagatingProps {
    pub fn empty() -> SitePropagatingProps {
        SitePropagatingProps {
            multitrack_price: SitePropagatingProp::empty(),
            presentation: SitePropagatingProp::empty()
        }
    }
}

impl<T> SiteTracedValue<T> {
    pub fn new(
        origin: Origin,
        value: T
    ) -> SiteTracedValue<T> {
        SiteTracedValue {
            origin,
            value
        }
    }
}
