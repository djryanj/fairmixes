// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::rc::Rc;

use slint::{
    ModelRc,
    VecModel
};

use faircamp_core::{
    Context,
    IdleSubdir,
    MultitrackSubdir,
    Site,
    SiteSubdir
};

use crate::{
    FlatNavigationItemData,
    GroupData,
    NavigationData,
    NavigationItemType,
    TreeNavigationItemData
};

pub fn navigation_data(
    context: &Context,
    site: &Site
) -> NavigationData {
    let mut artists = Vec::new();
    let mut catalogs = Vec::new();
    let groups = Vec::new();
    let mut invalid_dirs = Vec::new();
    let mut releases = Vec::new();
    let mut tree = Vec::new();

    let flat_item = FlatNavigationItemData::from_site(context, site);
    let tree_item = TreeNavigationItemData::from_site(context, site);

    tree.push(tree_item);

    let depth = 1;

    recurse_site_subdirs(
        &mut artists,
        &mut catalogs,
        depth,
        &site.dirs,
        groups,
        &mut invalid_dirs,
        &mut releases,
        &mut tree
    );

    // TODO: Use proper icu/unicode-based collation (or for instance the
    // `caseless` crate) for all sorting here

    artists.sort_by(|a, b| {
        a.label.to_lowercase().cmp(&b.label.to_lowercase())
    });

    catalogs.sort_by(|a, b| {
        a.label.to_lowercase().cmp(&b.label.to_lowercase())
    });

    // Sort tracks (by number or alphabetically) only for now
    releases.sort_by(|a, b| {
        if matches!(a.r#type, NavigationItemType::Track) &&
            matches!(b.r#type, NavigationItemType::Track) {
            if !a.number.is_empty() && !b.number.is_empty() {
                a.number.cmp(&b.number)
            } else {
                a.label.to_lowercase().cmp(&b.label.to_lowercase())
            }
        } else {
            Ordering::Equal
        }
    });

    // Sort tracks (by number or alphabetically) only for now
    tree.sort_by(|a, b| {
        if matches!(a.r#type, NavigationItemType::Track) &&
            matches!(b.r#type, NavigationItemType::Track) {
            if !a.number.is_empty() && !b.number.is_empty() {
                a.number.cmp(&b.number)
            } else {
                a.label.to_lowercase().cmp(&b.label.to_lowercase())
            }
        } else {
            Ordering::Equal
        }
    });

    NavigationData {
        artists: ModelRc::from(Rc::new(VecModel::from(artists))),
        catalogs: ModelRc::from(Rc::new(VecModel::from(catalogs))),
        invalid_dirs: ModelRc::from(Rc::new(VecModel::from(invalid_dirs))),
        releases: ModelRc::from(Rc::new(VecModel::from(releases))),
        site: flat_item,
        tree: ModelRc::from(Rc::new(VecModel::from(tree)))
    }
}

pub fn recurse_idle_subdirs(
    depth: i32,
    dirs: &[IdleSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<FlatNavigationItemData>,
    tree: &mut Vec<TreeNavigationItemData>
) {
    for dir in dirs {
        match dir {
            IdleSubdir::Invalid(invalid_dir) => {
                let flat_item = FlatNavigationItemData::from_invalid_dir(
                    groups.clone(),
                    &invalid_dir
                );

                invalid_dirs.push(flat_item);

                let tree_item = TreeNavigationItemData::from_invalid_dir(
                    depth,
                    &invalid_dir
                );

                tree.push(tree_item);
            }
            IdleSubdir::Valid(valid_dir) => {
                let tree_item = TreeNavigationItemData::from_valid_dir(
                    depth,
                    &valid_dir
                );

                tree.push(tree_item);
            }
        }
    }
}

pub fn recurse_multitrack_subdirs(
    depth: i32,
    dirs: &[MultitrackSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<FlatNavigationItemData>,
    releases: &mut Vec<FlatNavigationItemData>,
    tree: &mut Vec<TreeNavigationItemData>
) {
    for dir in dirs {
        match dir {
            MultitrackSubdir::Group(track_group) => {
                let tree_item = TreeNavigationItemData::from_track_group(
                    depth,
                    &track_group
                );

                tree.push(tree_item);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(
                    track_group.dir_name(),
                    &track_group.source_path,
                    NavigationItemType::TrackGroup
                );
                descendant_groups.push(group);

                recurse_multitrack_subdirs(
                    depth + 1,
                    &track_group.dirs,
                    descendant_groups,
                    invalid_dirs,
                    releases,
                    tree
                );
            }
            MultitrackSubdir::Invalid(invalid_dir) => {
                let flat_item = FlatNavigationItemData::from_invalid_dir(
                    groups.clone(),
                    &invalid_dir
                );

                invalid_dirs.push(flat_item);

                let tree_item = TreeNavigationItemData::from_invalid_dir(
                    depth,
                    &invalid_dir
                );

                tree.push(tree_item);
            }
            MultitrackSubdir::Track(track) => {
                let depth_in_list = 1;

                let flat_item = FlatNavigationItemData::from_track(
                    depth_in_list,
                    groups.clone(),
                    &track
                );

                releases.push(flat_item);

                let tree_item = TreeNavigationItemData::from_track(
                    depth,
                    &track
                );

                tree.push(tree_item);
            }
        }
    }
}

pub fn recurse_site_subdirs(
    artists: &mut Vec<FlatNavigationItemData>,
    catalogs: &mut Vec<FlatNavigationItemData>,
    depth: i32,
    dirs: &[SiteSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<FlatNavigationItemData>,
    releases: &mut Vec<FlatNavigationItemData>,
    tree: &mut Vec<TreeNavigationItemData>
) {
    for dir in dirs {
        match dir {
            SiteSubdir::Artist(artist) => {
                let flat_item = FlatNavigationItemData::from_artist(
                    groups.clone(),
                    &artist
                );

                artists.push(flat_item);

                let tree_item = TreeNavigationItemData::from_artist(
                    depth,
                    &artist
                );

                tree.push(tree_item);

                let mut descendant_groups = groups.clone();

                let group = GroupData::from(
                    artist.dir_name(),
                    &artist.source_path,
                    NavigationItemType::Artist
                );

                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &artist.dirs,
                    descendant_groups,
                    invalid_dirs,
                    tree
                );
            }
            SiteSubdir::Catalog(catalog) => {
                let flat_item = FlatNavigationItemData::from_catalog(
                    groups.clone(),
                    &catalog
                );

                catalogs.push(flat_item);

                let tree_item = TreeNavigationItemData::from_catalog(
                    depth,
                    &catalog
                );

                tree.push(tree_item);

                let mut descendant_groups = groups.clone();

                let group = GroupData::from(
                    catalog.dir_name(),
                    &catalog.source_path,
                    NavigationItemType::Catalog
                );

                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &catalog.dirs,
                    descendant_groups,
                    invalid_dirs,
                    tree
                );
            }
            SiteSubdir::Group(site_group) => {
                let tree_item = TreeNavigationItemData::from_site_group(
                    depth,
                    &site_group
                );

                tree.push(tree_item);

                let mut descendant_groups = groups.clone();

                let group = GroupData::from(
                    site_group.dir_name(),
                    &site_group.source_path,
                    NavigationItemType::SiteGroup
                );

                descendant_groups.push(group);

                recurse_site_subdirs(
                    artists,
                    catalogs,
                    depth + 1,
                    &site_group.dirs,
                    descendant_groups,
                    invalid_dirs,
                    releases,
                    tree
                );
            }
            SiteSubdir::Invalid(invalid_dir) => {
                let flat_item = FlatNavigationItemData::from_invalid_dir(
                    groups.clone(),
                    &invalid_dir
                );

                invalid_dirs.push(flat_item);

                let tree_item = TreeNavigationItemData::from_invalid_dir(
                    depth,
                    &invalid_dir
                );

                tree.push(tree_item);
            }
            SiteSubdir::Multitrack(multitrack) => {
                let flat_item = FlatNavigationItemData::from_multitrack(
                    groups.clone(),
                    &multitrack
                );

                releases.push(flat_item);

                let tree_item = TreeNavigationItemData::from_multitrack(
                    depth,
                    &multitrack
                );

                tree.push(tree_item);

                // TODO: Very soon we will need to get a combined
                // (and orderable - maybe by custom user site tree ordering)
                // Vec for the tracks of the release

                recurse_multitrack_subdirs(
                    depth + 1,
                    &multitrack.dirs,
                    groups.clone(),
                    invalid_dirs,
                    releases,
                    tree
                );

                for track in &multitrack.dirless_tracks {
                    let depth_in_list = 1;

                    let flat_item = FlatNavigationItemData::from_track(
                        depth_in_list,
                        groups.clone(),
                        &track
                    );

                    releases.push(flat_item);

                    let tree_item = TreeNavigationItemData::from_track(
                        depth + 1,
                        &track
                    );

                    tree.push(tree_item);
                }
            }
            SiteSubdir::Track(track) => {
                let depth_in_list = 0;

                let flat_item = FlatNavigationItemData::from_track(
                    depth_in_list,
                    groups.clone(),
                    &track
                );

                releases.push(flat_item);

                let tree_item = TreeNavigationItemData::from_track(
                    depth,
                    &track
                );

                tree.push(tree_item);

                let mut descendant_groups = groups.clone();

                let group = GroupData::from(
                    track.dir_name(),
                    &track.source_path,
                    NavigationItemType::Track
                );

                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &track.dirs,
                    descendant_groups,
                    invalid_dirs,
                    tree
                );
            }
        }
    }
}
