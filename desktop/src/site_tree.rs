// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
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
    GroupData,
    SiteTreeListItemData,
    SiteTreeData,
    SiteTreeDirData
};

pub fn recurse_idle_subdirs(
    depth: i32,
    dirs: &[IdleSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<SiteTreeListItemData>,
    site_tree_dirs: &mut Vec<SiteTreeDirData>
) {
    for dir in dirs {
        match dir {
            IdleSubdir::Invalid(invalid_dir) => {
                let list_item = SiteTreeListItemData::from_invalid_dir(
                    groups.clone(),
                    &invalid_dir
                );

                invalid_dirs.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_invalid_dir(
                    depth,
                    &invalid_dir
                );

                site_tree_dirs.push(site_tree_dir);
            }
            IdleSubdir::Valid(valid_dir) => {
                let site_tree_dir = SiteTreeDirData::from_valid_dir(
                    depth,
                    &valid_dir
                );

                site_tree_dirs.push(site_tree_dir);
            }
        }
    }
}

pub fn recurse_multitrack_subdirs(
    depth: i32,
    dirs: &[MultitrackSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<SiteTreeListItemData>,
    releases: &mut Vec<SiteTreeListItemData>,
    site_tree_dirs: &mut Vec<SiteTreeDirData>
) {
    for dir in dirs {
        match dir {
            MultitrackSubdir::Group(multitrack_group) => {
                let site_tree_dir = SiteTreeDirData::from_multitrack_group(
                    depth,
                    &multitrack_group
                );

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(multitrack_group.dir_name(), &multitrack_group.source_path);
                descendant_groups.push(group);

                recurse_multitrack_subdirs(
                    depth + 1,
                    &multitrack_group.dirs,
                    descendant_groups,
                    invalid_dirs,
                    releases,
                    site_tree_dirs
                );
            }
            MultitrackSubdir::Invalid(invalid_dir) => {
                let list_item = SiteTreeListItemData::from_invalid_dir(
                    groups.clone(),
                    &invalid_dir
                );

                invalid_dirs.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_invalid_dir(
                    depth,
                    &invalid_dir
                );

                site_tree_dirs.push(site_tree_dir);
            }
            MultitrackSubdir::Track(track) => {
                let depth_in_list = 1;

                let list_item = SiteTreeListItemData::from_track(
                    depth_in_list,
                    groups.clone(),
                    &track
                );

                releases.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_track(
                    depth,
                    &track
                );

                site_tree_dirs.push(site_tree_dir);
            }
        }
    }
}

pub fn recurse_site_subdirs(
    artists: &mut Vec<SiteTreeListItemData>,
    catalogs: &mut Vec<SiteTreeListItemData>,
    depth: i32,
    dirs: &[SiteSubdir],
    groups: Vec<GroupData>,
    invalid_dirs: &mut Vec<SiteTreeListItemData>,
    releases: &mut Vec<SiteTreeListItemData>,
    site_tree_dirs: &mut Vec<SiteTreeDirData>
) {
    for dir in dirs {
        match dir {
            SiteSubdir::Artist(artist) => {
                let list_item = SiteTreeListItemData::from_artist(
                    groups.clone(),
                    &artist
                );

                artists.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_artist(
                    depth,
                    &artist
                );

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(artist.dir_name(), &artist.source_path);
                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &artist.dirs,
                    descendant_groups,
                    invalid_dirs,
                    site_tree_dirs
                );
            }
            SiteSubdir::Catalog(catalog) => {
                let list_item = SiteTreeListItemData::from_catalog(
                    groups.clone(),
                    &catalog
                );

                catalogs.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_catalog(
                    depth,
                    &catalog
                );

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(catalog.dir_name(), &catalog.source_path);
                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &catalog.dirs,
                    descendant_groups,
                    invalid_dirs,
                    site_tree_dirs
                );
            }
            SiteSubdir::Group(site_group) => {
                let site_tree_dir = SiteTreeDirData::from_site_group(
                    depth,
                    &site_group
                );

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(site_group.dir_name(), &site_group.source_path);
                descendant_groups.push(group);

                recurse_site_subdirs(
                    artists,
                    catalogs,
                    depth + 1,
                    &site_group.dirs,
                    descendant_groups,
                    invalid_dirs,
                    releases,
                    site_tree_dirs
                );
            }
            SiteSubdir::Invalid(invalid_dir) => {
                let list_item = SiteTreeListItemData::from_invalid_dir(
                    groups.clone(),
                    &invalid_dir
                );

                invalid_dirs.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_invalid_dir(
                    depth,
                    &invalid_dir
                );

                site_tree_dirs.push(site_tree_dir);
            }
            SiteSubdir::Multitrack(multitrack) => {
                let list_item = SiteTreeListItemData::from_multitrack(
                    groups.clone(),
                    &multitrack
                );

                releases.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_multitrack(
                    depth,
                    &multitrack
                );

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(multitrack.dir_name(), &multitrack.source_path);
                descendant_groups.push(group);

                // TODO: Very soon we will need to get a combined
                // (and orderable - maybe by custom user site tree ordering)
                // Vec for the tracks of the release

                recurse_multitrack_subdirs(
                    depth + 1,
                    &multitrack.dirs,
                    descendant_groups,
                    invalid_dirs,
                    releases,
                    site_tree_dirs
                );

                for track in &multitrack.dirless_tracks {
                    let depth = 1;

                    let list_item = SiteTreeListItemData::from_track(
                        depth,
                        groups.clone(),
                        &track
                    );

                    releases.push(list_item);

                    let site_tree_dir = SiteTreeDirData::from_track(
                        depth + 1,
                        &track
                    );

                    site_tree_dirs.push(site_tree_dir);
                }
            }
            SiteSubdir::Track(track) => {
                let depth_in_list = 0;

                let list_item = SiteTreeListItemData::from_track(
                    depth_in_list,
                    groups.clone(),
                    &track
                );

                releases.push(list_item);

                let site_tree_dir = SiteTreeDirData::from_track(
                    depth,
                    &track
                );

                site_tree_dirs.push(site_tree_dir);

                let mut descendant_groups = groups.clone();
                let group = GroupData::from(track.dir_name(), &track.source_path);
                descendant_groups.push(group);

                recurse_idle_subdirs(
                    depth + 1,
                    &track.dirs,
                    descendant_groups,
                    invalid_dirs,
                    site_tree_dirs
                );
            }
        }
    }
}

pub fn site_tree(
    context: &Context,
    site: &Site
) -> SiteTreeData {
    let mut artists = Vec::new();
    let mut catalogs = Vec::new();
    let groups = Vec::new();
    let mut invalid_dirs = Vec::new();
    let mut releases = Vec::new();
    let mut site_tree_dirs = Vec::new();

    let site_tree_dir = SiteTreeDirData::from_site(context, site);
    let site_list_item = SiteTreeListItemData::from_site(context, site);

    site_tree_dirs.push(site_tree_dir);

    let depth = 1;

    recurse_site_subdirs(
        &mut artists,
        &mut catalogs,
        depth,
        &site.dirs,
        groups,
        &mut invalid_dirs,
        &mut releases,
        &mut site_tree_dirs
    );

    SiteTreeData {
        artists: ModelRc::from(Rc::new(VecModel::from(artists))),
        catalogs: ModelRc::from(Rc::new(VecModel::from(catalogs))),
        dirs: ModelRc::from(Rc::new(VecModel::from(site_tree_dirs))),
        invalid_dirs: ModelRc::from(Rc::new(VecModel::from(invalid_dirs))),
        releases: ModelRc::from(Rc::new(VecModel::from(releases))),
        site: site_list_item
    }
}
