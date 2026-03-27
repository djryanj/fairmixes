// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::{
    Artist,
    Catalog,
    Context,
    Multitrack,
    MultitrackGroup,
    InvalidDir,
    Site,
    SiteGroup,
    Track,
    ValidDir
};

use crate::{
    Folding,
    GroupData,
    SiteTreeDirData,
    SiteTreeDirType,
    SiteTreeListItemData
};

impl SiteTreeListItemData {
    pub fn from_artist(
        groups: Vec<GroupData>,
        artist: &Artist
    ) -> SiteTreeListItemData {
        let errors = artist.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let index_page = artist.index_page();
        let label = SharedString::from(artist.name());
        let offline = artist.offline();
        let source_path = SharedString::from(artist.source_path.filesystem_relative());
        let unlisted = artist.unlisted();

        SiteTreeListItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfoldable,
            groups,
            index_page,
            label,
            offline,
            source_path,
            r#type: SiteTreeDirType::Artist,
            unlisted
        }
    }

    pub fn from_catalog(
        groups: Vec<GroupData>,
        catalog: &Catalog
    ) -> SiteTreeListItemData {
        let errors = catalog.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let index_page = catalog.index_page();
        let label = SharedString::from(catalog.title());
        let offline = catalog.offline();
        let source_path = SharedString::from(catalog.source_path.filesystem_relative());
        let unlisted = catalog.unlisted();

        SiteTreeListItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfoldable,
            groups,
            index_page,
            label,
            offline,
            source_path,
            r#type: SiteTreeDirType::Catalog,
            unlisted
        }
    }

    pub fn from_invalid_dir(
        groups: Vec<GroupData>,
        invalid_dir: &InvalidDir
    ) -> SiteTreeListItemData {
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let label = SharedString::from(invalid_dir.dir_name());
        let source_path = SharedString::from(invalid_dir.source_path.filesystem_relative());

        SiteTreeListItemData {
            depth: 0,
            errors: 1,
            filtered: false,
            folding: Folding::Unfoldable,
            groups,
            index_page: false,
            label,
            offline: false,
            source_path,
            r#type: SiteTreeDirType::Invalid,
            unlisted: false
        }
    }

    pub fn from_multitrack(
        groups: Vec<GroupData>,
        multitrack: &Multitrack
    ) -> SiteTreeListItemData {
        let errors = multitrack.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let index_page = multitrack.index_page();
        let label = SharedString::from(multitrack.title());
        let offline = multitrack.offline();
        let source_path = SharedString::from(multitrack.source_path.filesystem_relative());
        let unlisted = multitrack.unlisted();

        SiteTreeListItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Folded,
            groups,
            index_page,
            label,
            offline,
            source_path,
            r#type: SiteTreeDirType::Multitrack,
            unlisted
        }
    }

    pub fn from_site(context: &Context, site: &Site) -> SiteTreeListItemData {
        let errors = site.local_error_count() as i32;
        let label = SharedString::from(site.title(context));

        SiteTreeListItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfoldable,
            groups: ModelRc::from(Rc::new(VecModel::from(Vec::new()))),
            index_page: false,
            label,
            offline: false,
            source_path: SharedString::new(),
            r#type: SiteTreeDirType::Site,
            unlisted: false
        }
    }

    pub fn from_track(
        depth: i32,
        groups: Vec<GroupData>,
        track: &Track
    ) -> SiteTreeListItemData {
        let errors = track.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let index_page = track.index_page();
        let label = SharedString::from(track.title());
        let offline = track.offline();
        let source_path = SharedString::from(track.source_path.filesystem_relative());
        let unlisted = track.unlisted();

        SiteTreeListItemData {
            depth,
            errors,
            filtered: depth > 0,
            folding: Folding::Unfoldable,
            groups,
            index_page,
            label,
            offline,
            source_path,
            r#type: SiteTreeDirType::Track,
            unlisted
        }
    }
}

impl SiteTreeDirData {
    pub fn from_artist(
        depth: i32,
        artist: &Artist
    ) -> SiteTreeDirData {
        let errors = artist.local_error_count() as i32;
        let index_page = artist.index_page();
        let label = SharedString::from(artist.name());
        let offline = artist.offline();
        let source_path = SharedString::from(artist.source_path.filesystem_relative());
        let unlisted = artist.unlisted();

        SiteTreeDirData {
            depth,
            errors,
            filtered: depth > 1,
            folding: Folding::Folded,
            label,
            index_page,
            offline,
            source_path,
            r#type: SiteTreeDirType::Artist,
            unlisted
        }
    }

    pub fn from_catalog(
        depth: i32,
        catalog: &Catalog
    ) -> SiteTreeDirData {
        let errors = catalog.local_error_count() as i32;
        let index_page = catalog.index_page();
        let label = SharedString::from(catalog.title());
        let offline = catalog.offline();
        let source_path = SharedString::from(catalog.source_path.filesystem_relative());
        let unlisted = catalog.unlisted();

        SiteTreeDirData {
            depth,
            errors,
            filtered: depth > 1,
            folding: Folding::Folded,
            label,
            index_page,
            offline,
            source_path,
            r#type: SiteTreeDirType::Catalog,
            unlisted
        }
    }

    pub fn from_invalid_dir(
        depth: i32,
        invalid_dir: &InvalidDir
    ) -> SiteTreeDirData {
        let label = SharedString::from(invalid_dir.dir_name());
        let source_path = SharedString::from(invalid_dir.source_path.filesystem_relative());

        SiteTreeDirData {
            depth,
            errors: 1,
            filtered: depth > 1,
            folding: Folding::Unfoldable,
            index_page: false,
            label,
            offline: false,
            source_path,
            r#type: SiteTreeDirType::Invalid,
            unlisted: false
        }
    }

    pub fn from_multitrack(
        depth: i32,
        multitrack: &Multitrack
    ) -> SiteTreeDirData {
        let errors = multitrack.local_error_count() as i32;
        let index_page = multitrack.index_page();
        let label = SharedString::from(multitrack.title());
        let offline = multitrack.offline();
        let source_path = SharedString::from(multitrack.source_path.filesystem_relative());
        let unlisted = multitrack.unlisted();

        SiteTreeDirData {
            depth,
            errors,
            filtered: depth > 1,
            folding: Folding::Folded,
            label,
            index_page,
            offline,
            source_path,
            r#type: SiteTreeDirType::Multitrack,
            unlisted
        }
    }

    pub fn from_multitrack_group(
        depth: i32,
        multitrack_group: &MultitrackGroup
    ) -> SiteTreeDirData {
        let errors = multitrack_group.local_error_count() as i32;
        let label = SharedString::from(multitrack_group.dir_name());
        let source_path = SharedString::from(multitrack_group.source_path.filesystem_relative());

        SiteTreeDirData {
            depth,
            errors,
            filtered: true,
            folding: Folding::Folded,
            index_page: false,
            label,
            offline: false,
            source_path,
            r#type: SiteTreeDirType::MultitrackGroup,
            unlisted: false
        }
    }

    pub fn from_site(context: &Context, site: &Site) -> SiteTreeDirData {
        let errors = site.local_error_count() as i32;
        let label = SharedString::from(site.title(context));

        SiteTreeDirData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfolded,
            label,
            index_page: false,
            offline: false,
            source_path: SharedString::new(),
            r#type: SiteTreeDirType::Site,
            unlisted: false
        }
    }

    pub fn from_site_group(
        depth: i32,
        site_group: &SiteGroup
    ) -> SiteTreeDirData {
        let errors = site_group.local_error_count() as i32;
        let label = SharedString::from(site_group.dir_name());
        let source_path = SharedString::from(site_group.source_path.filesystem_relative());

        SiteTreeDirData {
            depth,
            errors,
            filtered: depth > 1,
            folding: Folding::Folded,
            index_page: false,
            label,
            offline: false,
            source_path,
            r#type: SiteTreeDirType::SiteGroup,
            unlisted: false
        }
    }

    pub fn from_track(
        depth: i32,
        track: &Track
    ) -> SiteTreeDirData {
        let errors = track.local_error_count() as i32;
        let index_page = track.index_page();
        let label = SharedString::from(track.title());
        let offline = track.offline();
        let source_path = SharedString::from(track.source_path.filesystem_relative());
        let unlisted = track.unlisted();

        SiteTreeDirData {
            depth,
            errors,
            filtered: depth > 1,
            folding: Folding::Folded,
            label,
            index_page,
            offline,
            source_path,
            r#type: SiteTreeDirType::Track,
            unlisted
        }
    }

    pub fn from_valid_dir(
        depth: i32,
        valid_dir: &ValidDir
    ) -> SiteTreeDirData {
        let label = SharedString::from(valid_dir.dir_name());
        let source_path = SharedString::from(valid_dir.source_path.filesystem_relative());

        SiteTreeDirData {
            depth,
            errors: 0,
            filtered: depth > 1,
            folding: Folding::Folded,
            index_page: false,
            label,
            offline: false,
            source_path,
            r#type: SiteTreeDirType::Valid,
            unlisted: false
        }
    }
}
