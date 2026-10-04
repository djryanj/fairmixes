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
    ReleaseRef,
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
    let groups = Vec::new();
    let mut invalid_dirs = Vec::new();
    let mut tree = Vec::new();

    let flat_item = FlatNavigationItemData::from_site(context, site);
    let tree_item = TreeNavigationItemData::from_site(context, site);

    tree.push(tree_item);

    let depth = 1;

    recurse_site_subdirs(
        depth,
        &site.dirs,
        groups,
        &mut invalid_dirs,
        &mut tree
    );

    let artists = site.artists_with_groups_in_alphabetical_order()
        .iter()
        .map(|artist_with_groups| {
            let groups = artist_with_groups.groups
                .iter()
                .map(|site_group| {
                    GroupData::from(
                        site_group.dir_name(),
                        &site_group.source_path,
                        NavigationItemType::SiteGroup
                    )
                })
                .collect::<Vec<_>>();

            FlatNavigationItemData::from_artist(
                &artist_with_groups.artist,
                groups
            )
        })
        .collect::<Vec<_>>();

    let catalogs = site.catalogs_with_groups_in_alphabetical_order()
        .iter()
        .map(|catalog_with_groups| {
            let groups = catalog_with_groups.groups
                .iter()
                .map(|site_group| {
                    GroupData::from(
                        site_group.dir_name(),
                        &site_group.source_path,
                        NavigationItemType::SiteGroup
                    )

                })
                .collect::<Vec<_>>();

            FlatNavigationItemData::from_catalog(
                &catalog_with_groups.catalog,
                groups
            )
        })
        .collect::<Vec<_>>();

    let mut releases = Vec::new();
    for release_with_groups in site.releases_with_groups_in_alphabetical_order() {
        let release_groups = release_with_groups.groups
            .iter()
            .map(|site_group| {
                GroupData::from(
                    site_group.dir_name(),
                    &site_group.source_path,
                    NavigationItemType::SiteGroup
                )

            })
            .collect::<Vec<_>>();

        match release_with_groups.release {
            ReleaseRef::Multitrack(multitrack) => {
                let flat_item = FlatNavigationItemData::from_multitrack(
                    release_groups.clone(),
                    multitrack
                );

                releases.push(flat_item);

                // Append tracks
                for track_with_groups in multitrack.tracks_with_groups_in_navigation_order() {
                    let depth_in_list = 1;

                    let mut track_groups = release_groups.clone();

                    for track_group in track_with_groups.groups {
                        let group_data = GroupData::from(
                            track_group.dir_name(),
                            &track_group.source_path,
                            NavigationItemType::TrackGroup
                        );

                        track_groups.push(group_data);
                    }

                    let flat_item = FlatNavigationItemData::from_track(
                        depth_in_list,
                        track_groups,
                        &track_with_groups.track
                    );

                    releases.push(flat_item);
                }
            }
            ReleaseRef::Track(track) => {
                let depth_in_list = 0;

                let flat_item = FlatNavigationItemData::from_track(
                    depth_in_list,
                    release_groups,
                    track
                );

                releases.push(flat_item);
            }
        };
    }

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

                let mut descendant_groups = groups.clone();

                let group = GroupData::from(
                    valid_dir.dir_name(),
                    &valid_dir.source_path,
                    NavigationItemType::Valid
                );

                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &valid_dir.dirs,
                    descendant_groups,
                    invalid_dirs,
                    tree
                );
            }
        }
    }
}

pub fn recurse_multitrack_subdirs(
    depth: i32,
    dirs: &[MultitrackSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<FlatNavigationItemData>,
    tree: &mut Vec<TreeNavigationItemData>
) {
    let mut dirs_sorted = dirs.to_vec();

    dirs_sorted.sort_by(|a, b| {
        match (a, b) {
            (MultitrackSubdir::Track(a_track), MultitrackSubdir::Track(b_track)) => {
                // TODO: Use proper icu/unicode-based collation (or for instance
                // the `caseless` crate) for sorting
                match (a_track.number(), b_track.number()) {
                    (Some(a_number), Some(b_number)) => a_number.cmp(&b_number),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => a_track.title().cmp(&b_track.title())
                }
            }
            (MultitrackSubdir::Track(_), _) => Ordering::Less,
            (_, MultitrackSubdir::Track(_)) => Ordering::Greater,
            _ => {
                let a_criterion = match a {
                    MultitrackSubdir::Group(track_group) => track_group.dir_name(),
                    MultitrackSubdir::Invalid(invalid_dir) => invalid_dir.dir_name(),
                    MultitrackSubdir::Track(_) => unreachable!()
                };

                let b_criterion = match b {
                    MultitrackSubdir::Group(track_group) => track_group.dir_name(),
                    MultitrackSubdir::Invalid(invalid_dir) => invalid_dir.dir_name(),
                    MultitrackSubdir::Track(_) => unreachable!()
                };

                a_criterion.cmp(&b_criterion)
            }
        }
    });

    for dir in dirs_sorted {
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

pub fn recurse_site_subdirs(
    depth: i32,
    dirs: &[SiteSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<FlatNavigationItemData>,
    tree: &mut Vec<TreeNavigationItemData>
) {
    for dir in dirs {
        match dir {
            SiteSubdir::Artist(artist) => {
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
                    depth + 1,
                    &site_group.dirs,
                    descendant_groups,
                    invalid_dirs,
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
                    tree
                );

                let mut dirless_tracks_sorted = multitrack.dirless_tracks.clone();

                dirless_tracks_sorted.sort_by(|a, b| {
                    // TODO: Use proper icu/unicode-based collation (or for instance
                    // the `caseless` crate) for sorting
                    match (a.number(), b.number()) {
                        (Some(a_number), Some(b_number)) => a_number.cmp(&b_number),
                        (Some(_), None) => Ordering::Less,
                        (None, Some(_)) => Ordering::Greater,
                        (None, None) => a.title().cmp(&b.title())
                    }
                });

                for track in dirless_tracks_sorted {
                    let tree_item = TreeNavigationItemData::from_track(
                        depth + 1,
                        &track
                    );

                    tree.push(tree_item);
                }
            }
            SiteSubdir::Track(track) => {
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
