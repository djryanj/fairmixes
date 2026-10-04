// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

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
    InvalidDir,
    Site,
    SiteGroup,
    Track,
    TrackGroup,
    ValidDir
};

use crate::{
    FlatNavigationItemData,
    Folding,
    GroupData,
    NavigationItemType,
    TreeNavigationItemData
};

impl FlatNavigationItemData {
    pub fn from_artist(
        artist: &Artist,
        groups: Vec<GroupData>
    ) -> FlatNavigationItemData {
        let errors = artist.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let homepage = artist.homepage();
        let label = SharedString::from(artist.name());
        let offline = artist.offline();
        let source_path = SharedString::from(artist.source_path.normalized());
        let unlisted = artist.unlisted();

        FlatNavigationItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfoldable,
            groups,
            homepage,
            label,
            number: SharedString::new(),
            offline,
            source_path,
            r#type: NavigationItemType::Artist,
            unlisted
        }
    }

    pub fn from_catalog(
        catalog: &Catalog,
        groups: Vec<GroupData>
    ) -> FlatNavigationItemData {
        let errors = catalog.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let homepage = catalog.homepage();
        let label = SharedString::from(catalog.title());
        let offline = catalog.offline();
        let source_path = SharedString::from(catalog.source_path.normalized());
        let unlisted = catalog.unlisted();

        FlatNavigationItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfoldable,
            groups,
            homepage,
            label,
            number: SharedString::new(),
            offline,
            source_path,
            r#type: NavigationItemType::Catalog,
            unlisted
        }
    }

    pub fn from_invalid_dir(
        groups: Vec<GroupData>,
        invalid_dir: &InvalidDir
    ) -> FlatNavigationItemData {
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let label = SharedString::from(invalid_dir.dir_name());
        let source_path = SharedString::from(invalid_dir.source_path.normalized());

        FlatNavigationItemData {
            depth: 0,
            errors: 1,
            filtered: false,
            folding: Folding::Unfoldable,
            groups,
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path,
            r#type: NavigationItemType::Invalid,
            unlisted: false
        }
    }

    pub fn from_multitrack(
        foldable: bool,
        groups: Vec<GroupData>,
        multitrack: &Multitrack
    ) -> FlatNavigationItemData {
        let errors = multitrack.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let homepage = multitrack.homepage();
        let label = SharedString::from(multitrack.title());
        let offline = multitrack.offline();
        let source_path = SharedString::from(multitrack.source_path.normalized());
        let unlisted = multitrack.unlisted();

        FlatNavigationItemData {
            depth: 0,
            errors,
            filtered: false,
            folding,
            groups,
            homepage,
            label,
            number: SharedString::new(),
            offline,
            source_path,
            r#type: NavigationItemType::Multitrack,
            unlisted
        }
    }

    pub fn from_site(context: &Context, site: &Site) -> FlatNavigationItemData {
        let errors = site.local_error_count() as i32;
        let label = SharedString::from(site.forced_title(context));

        FlatNavigationItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfoldable,
            groups: ModelRc::from(Rc::new(VecModel::from(Vec::new()))),
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path: SharedString::new(),
            r#type: NavigationItemType::Site,
            unlisted: false
        }
    }

    pub fn from_track(
        depth: i32,
        groups: Vec<GroupData>,
        track: &Track
    ) -> FlatNavigationItemData {
        let errors = track.local_error_count() as i32;
        let groups = ModelRc::from(Rc::new(VecModel::from(groups)));
        let homepage = track.homepage();
        let label = SharedString::from(track.title());
        let offline = track.offline();
        let source_path = SharedString::from(track.source_path.normalized());
        let unlisted = track.unlisted();

        let number = track.number()
            .map(|number| format!("{number:02}").into())
            .unwrap_or(SharedString::new());

        FlatNavigationItemData {
            depth,
            errors,
            filtered: depth > 0,
            folding: Folding::Unfoldable,
            groups,
            homepage,
            label,
            number,
            offline,
            source_path,
            r#type: NavigationItemType::Track,
            unlisted
        }
    }
}

impl TreeNavigationItemData {
    pub fn from_artist(
        depth: i32,
        foldable: bool,
        artist: &Artist
    ) -> TreeNavigationItemData {
        let errors = artist.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let homepage = artist.homepage();
        let label = SharedString::from(artist.name());
        let offline = artist.offline();
        let source_path = SharedString::from(artist.source_path.normalized());
        let unlisted = artist.unlisted();

        TreeNavigationItemData {
            depth,
            errors,
            filtered: depth > 1,
            folding,
            homepage,
            label,
            number: SharedString::new(),
            offline,
            source_path,
            r#type: NavigationItemType::Artist,
            unlisted
        }
    }

    pub fn from_catalog(
        depth: i32,
        foldable: bool,
        catalog: &Catalog
    ) -> TreeNavigationItemData {
        let errors = catalog.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let homepage = catalog.homepage();
        let label = SharedString::from(catalog.title());
        let offline = catalog.offline();
        let source_path = SharedString::from(catalog.source_path.normalized());
        let unlisted = catalog.unlisted();

        TreeNavigationItemData {
            depth,
            errors,
            filtered: depth > 1,
            folding,
            homepage,
            label,
            number: SharedString::new(),
            offline,
            source_path,
            r#type: NavigationItemType::Catalog,
            unlisted
        }
    }

    pub fn from_invalid_dir(
        depth: i32,
        invalid_dir: &InvalidDir
    ) -> TreeNavigationItemData {
        let label = SharedString::from(invalid_dir.dir_name());
        let source_path = SharedString::from(invalid_dir.source_path.normalized());

        TreeNavigationItemData {
            depth,
            errors: 1,
            filtered: depth > 1,
            folding: Folding::Unfoldable,
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path,
            r#type: NavigationItemType::Invalid,
            unlisted: false
        }
    }

    pub fn from_multitrack(
        depth: i32,
        foldable: bool,
        multitrack: &Multitrack
    ) -> TreeNavigationItemData {
        let errors = multitrack.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let homepage = multitrack.homepage();
        let label = SharedString::from(multitrack.title());
        let offline = multitrack.offline();
        let source_path = SharedString::from(multitrack.source_path.normalized());
        let unlisted = multitrack.unlisted();

        TreeNavigationItemData {
            depth,
            errors,
            filtered: depth > 1,
            folding,
            homepage,
            label,
            number: SharedString::new(),
            offline,
            source_path,
            r#type: NavigationItemType::Multitrack,
            unlisted
        }
    }

    pub fn from_site(context: &Context, site: &Site) -> TreeNavigationItemData {
        let errors = site.local_error_count() as i32;
        let label = SharedString::from(site.forced_title(context));

        TreeNavigationItemData {
            depth: 0,
            errors,
            filtered: false,
            folding: Folding::Unfolded,
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path: SharedString::new(),
            r#type: NavigationItemType::Site,
            unlisted: false
        }
    }

    pub fn from_site_group(
        depth: i32,
        foldable: bool,
        site_group: &SiteGroup
    ) -> TreeNavigationItemData {
        let errors = site_group.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let label = SharedString::from(site_group.dir_name());
        let source_path = SharedString::from(site_group.source_path.normalized());

        TreeNavigationItemData {
            depth,
            errors,
            filtered: depth > 1,
            folding,
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path,
            r#type: NavigationItemType::SiteGroup,
            unlisted: false
        }
    }

    pub fn from_track(
        depth: i32,
        foldable: bool,
        track: &Track
    ) -> TreeNavigationItemData {
        let errors = track.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let homepage = track.homepage();
        let label = SharedString::from(track.title());
        let offline = track.offline();
        let source_path = SharedString::from(track.source_path.normalized());
        let unlisted = track.unlisted();

        let number = track.number()
            .map(|number| format!("{number:02}").into())
            .unwrap_or(SharedString::new());

        TreeNavigationItemData {
            depth,
            errors,
            filtered: depth > 1,
            folding,
            homepage,
            label,
            number,
            offline,
            source_path,
            r#type: NavigationItemType::Track,
            unlisted
        }
    }

    pub fn from_track_group(
        depth: i32,
        foldable: bool,
        track_group: &TrackGroup
    ) -> TreeNavigationItemData {
        let errors = track_group.local_error_count() as i32;
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let label = SharedString::from(track_group.dir_name());
        let source_path = SharedString::from(track_group.source_path.normalized());

        TreeNavigationItemData {
            depth,
            errors,
            filtered: true,
            folding,
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path,
            r#type: NavigationItemType::TrackGroup,
            unlisted: false
        }
    }

    pub fn from_valid_dir(
        depth: i32,
        foldable: bool,
        valid_dir: &ValidDir
    ) -> TreeNavigationItemData {
        let folding = if foldable { Folding::Folded } else { Folding::Unfoldable };
        let label = SharedString::from(valid_dir.dir_name());
        let source_path = SharedString::from(valid_dir.source_path.normalized());

        TreeNavigationItemData {
            depth,
            errors: 0,
            filtered: depth > 1,
            folding,
            homepage: false,
            label,
            number: SharedString::new(),
            offline: false,
            source_path,
            r#type: NavigationItemType::Valid,
            unlisted: false
        }
    }
}
