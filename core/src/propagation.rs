// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    DownloadAccess,
    DownloadFormat,
    ExtraDownloads,
    Feeds,
    PodcastPropagating,
    Price,
    SourceDir,
    StreamingQuality,
    TagAgenda,
    ThemePropagating,
    TrackNumbering
};

#[derive(Clone, Debug)]
pub struct NonPropagatingInOut<T> {
    incoming: T,
    incoming_origin: Origin,
    local: Option<T>,
    outgoing: Option<T>
}

#[derive(Clone, Debug)]
pub struct NonPropagatingOut<T> {
    default: T,
    local: Option<T>,
    outgoing: Option<T>
}

#[derive(Clone, Debug)]
pub enum Origin {
    Catalog,
    CatalogGroup(SourceDir),
    Release(SourceDir),
    ReleaseGroup(SourceDir),
    // TODO: Discard this and instead go for local defaults?
    // (i.e. the "default" is basically None (no setting at all), and
    // wherever we want to show the setting we pull the local default
    // fallback (which could be different in different contexts like track
    // vs. release vs. artist))
    SystemDefault,
    // TODO: Irrelevant in practice? (because track can not propagate anything
    // anywhere?)
    Track(SourceDir)
}

#[derive(Clone, Debug)]
pub struct Propagating<T> {
    incoming: T,
    incoming_origin: Origin,
}

#[derive(Clone, Debug)]
pub struct PropagatingIn<T> {
    incoming: T,
    incoming_origin: Origin,
    local: Option<T>
}

#[derive(Clone, Debug)]
pub struct PropagatingInOut<T> {
    incoming: T,
    incoming_origin: Origin,
    local: Option<T>,
    outgoing: Option<T>
}

#[derive(Clone, Debug)]
pub struct PropagatingOut<T> {
    default: T,
    local: Option<T>,
    outgoing: Option<T>
}

#[derive(Clone, Debug)]
pub struct PropagatingThrough<T> {
    incoming: T,
    incoming_origin: Origin,
    outgoing: Option<T>
}

#[derive(Clone, Debug)]
pub struct Propagation {
    pub copy_link: Propagating<bool>,
    pub download_codes: Propagating<Vec<String>>,
    pub embedding: Propagating<bool>,
    pub feeds: Propagating<Feeds>,
    pub m3u: Propagating<bool>,
    pub more_label: Propagating<Option<String>>,
    pub opengraph: Propagating<bool>,
    pub payment_info: Propagating<Option<String>>,
    pub podcast: PodcastPropagating,
    pub release_download_access: Propagating<DownloadAccess>,
    pub release_download_formats: Propagating<Vec<DownloadFormat>>,
    pub release_extra_downloads: Propagating<ExtraDownloads>,
    pub release_price: Propagating<Price>,
    pub speed_controls: Propagating<bool>,
    pub streaming_quality: Propagating<StreamingQuality>,
    pub tag_agenda: Propagating<TagAgenda>,
    pub theme: ThemePropagating,
    pub track_download_access: Propagating<DownloadAccess>,
    pub track_download_formats: Propagating<Vec<DownloadFormat>>,
    pub track_extra_downloads: Propagating<bool>,
    pub track_price: Propagating<Price>,
    pub track_numbering: Propagating<TrackNumbering>,
    pub unlock_info: Propagating<Option<String>>
}

impl<T> NonPropagatingInOut<T> {
    pub fn new(
        incoming: T,
        incoming_origin: Origin
    ) -> NonPropagatingInOut<T> {
        NonPropagatingInOut {
            incoming,
            incoming_origin,
            local: None,
            outgoing: None
        }
    }

    pub fn resolved(&self) -> &T {
        match &self.local {
            Some(local) => local,
            None => &self.incoming
        }
    }

    pub fn set_local(&mut self, value: T) {
        self.local = Some(value);
    }
}

impl<T: Clone> NonPropagatingInOut<T> {
    pub fn propagate(&self, origin: &Origin) -> Propagating<T> {
        if let Some(outgoing) = &self.outgoing {
            Propagating::new(outgoing.clone(), origin.clone())
        } else {
            Propagating::new(self.incoming.clone(), self.incoming_origin.clone())
        }
    }
}

impl<T> NonPropagatingOut<T> {
    pub fn new(default: T) -> NonPropagatingOut<T> {
        NonPropagatingOut {
            default,
            local: None,
            outgoing: None
        }
    }

    pub fn resolved(&self) -> &T {
        match &self.local {
            Some(local) => local,
            None => &self.default
        }
    }

    pub fn set_local(&mut self, value: T) {
        self.local = Some(value);
    }
}

impl<T: Clone> NonPropagatingOut<T> {
    pub fn propagate(&self) -> Propagating<T> {
        if let Some(outgoing) = &self.outgoing {
            Propagating::new(outgoing.clone(), Origin::Catalog)
        } else {
            Propagating::new(self.default.clone(), Origin::SystemDefault)
        }
    }
}

impl<T> Propagating<T> {
    pub fn new(
        incoming: T,
        incoming_origin: Origin
    ) -> Propagating<T> {
        Propagating {
            incoming,
            incoming_origin
        }
    }
}

impl<T: Clone> From<&PropagatingThrough<T>> for Propagating<T> {
    fn from(item: &PropagatingThrough<T>) -> Propagating<T> {
        if let Some(outgoing) = &item.outgoing {
            Propagating::new(outgoing.clone(), Origin::Catalog)
        } else {
            Propagating::new(item.incoming.clone(), item.incoming_origin.clone())
        }
    }
}

impl<T> Into<NonPropagatingInOut<T>> for Propagating<T> {
    fn into(self) -> NonPropagatingInOut<T> {
        NonPropagatingInOut::new(self.incoming, self.incoming_origin)
    }
}

impl<T> Into<PropagatingIn<T>> for Propagating<T> {
    fn into(self) -> PropagatingIn<T> {
        PropagatingIn::new(self.incoming, self.incoming_origin)
    }
}

impl<T> Into<PropagatingInOut<T>> for Propagating<T> {
    fn into(self) -> PropagatingInOut<T> {
        PropagatingInOut::new(self.incoming, self.incoming_origin)
    }
}

impl<T> Into<PropagatingThrough<T>> for Propagating<T> {
    fn into(self) -> PropagatingThrough<T> {
        PropagatingThrough::new(self.incoming, self.incoming_origin)
    }
}

impl<T> PropagatingIn<T> {
    pub fn new(
        incoming: T,
        incoming_origin: Origin
    ) -> PropagatingIn<T> {
        PropagatingIn {
            incoming,
            incoming_origin,
            local: None
        }
    }

    pub fn resolved(&self) -> &T {
        match &self.local {
            Some(local) => local,
            None => &self.incoming
        }
    }

    pub fn set_local(&mut self, value: T) {
        self.local = Some(value);
    }
}

impl<T> PropagatingInOut<T> {
    pub fn new(
        incoming: T,
        incoming_origin: Origin
    ) -> PropagatingInOut<T> {
        PropagatingInOut {
            incoming,
            incoming_origin,
            local: None,
            outgoing: None
        }
    }

    pub fn resolved(&self) -> &T {
        match &self.local {
            Some(local) => local,
            None => &self.incoming
        }
    }

    pub fn set_local(&mut self, value: T) {
        self.local = Some(value);
    }
}

impl<T: Clone> PropagatingInOut<T> {
    pub fn propagate(&self, origin: &Origin) -> Propagating<T> {
        if let Some(outgoing) = &self.outgoing {
            Propagating::new(outgoing.clone(), origin.clone())
        } else if let Some(local) = &self.local {
            Propagating::new(local.clone(), origin.clone())
        } else {
            Propagating::new(self.incoming.clone(), self.incoming_origin.clone())
        }
    }
}

impl<T> PropagatingOut<T> {
    pub fn mutate_local(
        &mut self,
        mutation: impl FnOnce(&mut Option<T>)
    ) {
        mutation(&mut self.local);
    }

    pub fn new(default: T) -> PropagatingOut<T> {
        PropagatingOut {
            default,
            local: None,
            outgoing: None
        }
    }

    pub fn resolved(&self) -> &T {
        match &self.local {
            Some(local) => local,
            None => &self.default
        }
    }

    pub fn set_local(&mut self, value: T) {
        self.local = Some(value);
    }
}

impl<T: Clone> PropagatingOut<T> {
    pub fn propagate(&self) -> Propagating<T> {
        if let Some(outgoing) = &self.outgoing {
            Propagating::new(outgoing.clone(), Origin::Catalog)
        } else if let Some(local) = &self.local {
            Propagating::new(local.clone(), Origin::Catalog)
        } else {
            Propagating::new(self.default.clone(), Origin::SystemDefault)
        }
    }
}

impl<T: Clone> Into<Propagating<T>> for PropagatingOut<T> {
    fn into(self) -> Propagating<T> {
        if let Some(outgoing) = &self.outgoing {
            Propagating::new(outgoing.clone(), Origin::Catalog)
        } else if let Some(local) = &self.local {
            Propagating::new(local.clone(), Origin::Catalog)
        } else {
            Propagating::new(self.default.clone(), Origin::SystemDefault)
        }
    }
}

impl<T> PropagatingThrough<T> {
    pub fn new(
        incoming: T,
        incoming_origin: Origin
    ) -> PropagatingThrough<T> {
        PropagatingThrough {
            incoming,
            incoming_origin,
            outgoing: None
        }
    }

    pub fn set_outgoing(&mut self, value: T) {
        self.outgoing = Some(value);
    }
}

impl<T: Clone> PropagatingThrough<T> {
    pub fn propagate(&self, origin: &Origin) -> Propagating<T> {
        if let Some(outgoing) = &self.outgoing {
            Propagating::new(outgoing.clone(), origin.clone())
        } else {
            Propagating::new(self.incoming.clone(), self.incoming_origin.clone())
        }
    }
}
