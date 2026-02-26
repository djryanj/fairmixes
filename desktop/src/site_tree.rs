// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::{
    Catalog,
    CatalogSubdir,
    IdleSubdir,
    ReleaseSubdir
};

use crate::{
    SiteTreeListItemData,
    SiteTreeData,
    SiteTreeDirData,
    SiteTreeDirType
};

pub fn recurse_catalog_subdirs(
    artists: &mut Vec<SiteTreeListItemData>,
    depth: i32,
    dirs: &[CatalogSubdir],
    groups: Vec<SharedString>,
    releases: &mut Vec<SiteTreeListItemData>,
    site_tree_dirs: &mut Vec<SiteTreeDirData>
) {
    for dir in dirs {
        match dir {
            CatalogSubdir::Artist(artist) => {
                // Register in artist list

                let list_item = SiteTreeListItemData {
                    filtered: false,
                    groups: ModelRc::from(Rc::new(VecModel::from(groups.clone()))),
                    label: SharedString::from(artist.name()),
                    source_dir: artist.source_dir.filesystem_relative().into()
                };

                artists.push(list_item);

                // Register in directory tree view

                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(artist.name()),
                    source_dir: artist.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Artist
                };

                site_tree_dirs.push(site_tree_dir);

                // TODO: Not actually relevant for artist subdirs? (no function, no need to display?)
                let mut descendant_groups = groups.clone();
                descendant_groups.push(SharedString::from(artist.dir_name()));

                recurse_idle_subdirs(
                    depth + 1,
                    &artist.dirs,
                    descendant_groups,
                    site_tree_dirs
                );
            }
            CatalogSubdir::Group(catalog_group) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(catalog_group.dir_name()),
                    source_dir: catalog_group.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::CatalogGroup
                };

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                descendant_groups.push(SharedString::from(catalog_group.dir_name()));

                recurse_catalog_subdirs(
                    artists,
                    depth + 1,
                    &catalog_group.dirs,
                    descendant_groups,
                    releases,
                    site_tree_dirs
                );
            }
            CatalogSubdir::Invalid(invalid_dir) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(invalid_dir.dir_name()),
                    source_dir: invalid_dir.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Invalid
                };

                site_tree_dirs.push(site_tree_dir);
            }
            CatalogSubdir::Release(release) => {
                // Register in release list

                let list_item = SiteTreeListItemData {
                    filtered: false,
                    groups: ModelRc::from(Rc::new(VecModel::from(groups.clone()))),
                    label: SharedString::from(&release.title()),
                    source_dir: release.source_dir.filesystem_relative().into()
                };

                releases.push(list_item);

                // Register in directory tree view

                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(&release.title()),
                    source_dir: release.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Multitrack
                };

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                descendant_groups.push(SharedString::from(release.dir_name()));

                recurse_release_subdirs(
                    depth + 1,
                    &release.dirs,
                    descendant_groups,
                    site_tree_dirs
                );
            }
            CatalogSubdir::Track(track) => {
                // Register in release list

                let list_item = SiteTreeListItemData {
                    filtered: false,
                    groups: ModelRc::from(Rc::new(VecModel::from(groups.clone()))),
                    label: SharedString::from(&track.title()),
                    source_dir: track.source_dir.filesystem_relative().into()
                };

                releases.push(list_item);

                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(&track.title()),
                    source_dir: track.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Track
                };

                site_tree_dirs.push(site_tree_dir);

                // TODO: Not actually relevant for track subdirs? (no function, no need to display?)
                let mut descendant_groups = groups.clone();
                descendant_groups.push(SharedString::from(track.dir_name()));

                recurse_idle_subdirs(
                    depth + 1,
                    &track.dirs,
                    descendant_groups,
                    site_tree_dirs
                );
            }
        }
    }
}

pub fn recurse_idle_subdirs(
    depth: i32,
    dirs: &[IdleSubdir],
    groups: Vec<SharedString>,
    site_tree_dirs: &mut Vec<SiteTreeDirData>
) {
    for dir in dirs {
        match dir {
            IdleSubdir::Invalid(invalid_dir) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(invalid_dir.dir_name()),
                    source_dir: invalid_dir.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Invalid
                };

                site_tree_dirs.push(site_tree_dir);
            }
            IdleSubdir::Valid(valid_dir) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(valid_dir.dir_name()),
                    source_dir: valid_dir.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Valid
                };

                site_tree_dirs.push(site_tree_dir);
            }
        }
    }
}

pub fn recurse_release_subdirs(
    depth: i32,
    dirs: &[ReleaseSubdir],
    groups: Vec<SharedString>,
    site_tree_dirs: &mut Vec<SiteTreeDirData>
) {
    // TODO: Track also can have groups and that should be represented in ListItem?
    // (meaning that list items also need a type?)

    for dir in dirs {
        match dir {
            ReleaseSubdir::Group(catalog_group) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(catalog_group.dir_name()),
                    source_dir: catalog_group.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::CatalogGroup
                };

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                descendant_groups.push(SharedString::from(catalog_group.dir_name()));

                recurse_release_subdirs(
                    depth + 1,
                    &catalog_group.dirs,
                    descendant_groups,
                    site_tree_dirs
                );
            }
            ReleaseSubdir::Invalid(invalid_dir) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(invalid_dir.dir_name()),
                    source_dir: invalid_dir.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Invalid
                };

                site_tree_dirs.push(site_tree_dir);
            }
            ReleaseSubdir::Track(track) => {
                let site_tree_dir = SiteTreeDirData {
                    depth,
                    filtered: false,
                    label: SharedString::from(&track.title()),
                    source_dir: track.source_dir.filesystem_relative().into(),
                    r#type: SiteTreeDirType::Track
                };

                site_tree_dirs.push(site_tree_dir);
            }
        }
    }
}

pub fn site_tree(catalog: &Catalog) -> SiteTreeData {
    let mut artists = Vec::new();
    let mut groups = Vec::new();
    let mut releases = Vec::new();
    let mut site_tree_dirs = Vec::new();

    let depth = 0;

    recurse_catalog_subdirs(
        &mut artists,
        depth,
        &catalog.dirs,
        groups,
        &mut releases,
        &mut site_tree_dirs
    );

    SiteTreeData {
        artists: ModelRc::from(Rc::new(VecModel::from(artists))),
        dirs: ModelRc::from(Rc::new(VecModel::from(site_tree_dirs))),
        releases: ModelRc::from(Rc::new(VecModel::from(releases)))
    }
}
