// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::sync::{Arc, Mutex};

use log::info;

use crate::{
    Cache,
    CatalogSubdir,
    Context,
    DownloadAccess,
    DownloadFormat,
    ExtraDownloads,
    FairDir,
    Feeds,
    Origin,
    PodcastPropagatingThrough,
    Price,
    Processing,
    Propagation,
    PropagatingThrough,
    Reporter,
    SourceDir,
    StreamingQuality,
    TagAgenda,
    ThemePropagatingThrough,
    TrackNumbering
};
use crate::manifest::read_catalog_group_manifest;

#[derive(Clone, Debug)]
pub struct CatalogGroup {
    pub copy_link: PropagatingThrough<bool>,
    pub dirs: Vec<CatalogSubdir>,
    pub download_codes: PropagatingThrough<Vec<String>>,
    pub embedding: PropagatingThrough<bool>,
    pub feeds: PropagatingThrough<Feeds>,
    pub m3u: PropagatingThrough<bool>,
    pub manifest_errors: Vec<String>,
    pub more_label: PropagatingThrough<Option<String>>,
    pub opengraph: PropagatingThrough<bool>,
    pub payment_info: PropagatingThrough<Option<String>>,
    pub podcast: PodcastPropagatingThrough,
    pub release_download_access: PropagatingThrough<DownloadAccess>,
    pub release_download_formats: PropagatingThrough<Vec<DownloadFormat>>,
    pub release_extra_downloads: PropagatingThrough<ExtraDownloads>,
    pub release_price: PropagatingThrough<Price>,
    pub source_dir: SourceDir,
    pub speed_controls: PropagatingThrough<bool>,
    pub streaming_quality: PropagatingThrough<StreamingQuality>,
    pub tag_agenda: PropagatingThrough<TagAgenda>,
    pub theme: ThemePropagatingThrough,
    pub track_download_access: PropagatingThrough<DownloadAccess>,
    pub track_download_formats: PropagatingThrough<Vec<DownloadFormat>>,
    pub track_extra_downloads: PropagatingThrough<bool>,
    pub track_price: PropagatingThrough<Price>,
    pub track_numbering: PropagatingThrough<TrackNumbering>,
    pub unlock_info: PropagatingThrough<Option<String>>
}

impl CatalogGroup {
    pub fn dir_name(&self) -> &str {
        self.source_dir.last_component_unchecked()
    }

    pub fn new(
        propagation: Propagation,
        source_dir: SourceDir
    ) -> CatalogGroup {
        CatalogGroup {
            copy_link: propagation.copy_link.into(),
            dirs: Vec::new(),
            download_codes: propagation.download_codes.into(),
            embedding: propagation.embedding.into(),
            feeds: propagation.feeds.into(),
            m3u: propagation.m3u.into(),
            manifest_errors: Vec::new(),
            more_label: propagation.more_label.into(),
            opengraph: propagation.opengraph.into(),
            payment_info: propagation.payment_info.into(),
            podcast: propagation.podcast.into(),
            release_download_access: propagation.release_download_access.into(),
            release_download_formats: propagation.release_download_formats.into(),
            release_extra_downloads: propagation.release_extra_downloads.into(),
            release_price: propagation.release_price.into(),
            source_dir,
            speed_controls: propagation.speed_controls.into(),
            streaming_quality: propagation.streaming_quality.into(),
            tag_agenda: propagation.tag_agenda.into(),
            theme: propagation.theme.into(),
            track_download_access: propagation.track_download_access.into(),
            track_download_formats: propagation.track_download_formats.into(),
            track_extra_downloads: propagation.track_extra_downloads.into(),
            track_price: propagation.track_price.into(),
            track_numbering: propagation.track_numbering.into(),
            unlock_info: propagation.unlock_info.into()
        }
    }

    pub fn propagate(&self, origin: &Origin) -> Propagation {
        Propagation {
            copy_link: self.copy_link.propagate(origin),
            download_codes: self.download_codes.propagate(origin),
            feeds: self.feeds.propagate(origin),
            embedding: self.embedding.propagate(origin),
            m3u: self.m3u.propagate(origin),
            more_label: self.more_label.propagate(origin),
            opengraph: self.opengraph.propagate(origin),
            payment_info: self.payment_info.propagate(origin),
            podcast: self.podcast.propagate(origin),
            release_download_access: self.release_download_access.propagate(origin),
            release_download_formats: self.release_download_formats.propagate(origin),
            release_extra_downloads: self.release_extra_downloads.propagate(origin),
            release_price: self.release_price.propagate(origin),
            speed_controls: self.speed_controls.propagate(origin),
            streaming_quality: self.streaming_quality.propagate(origin),
            tag_agenda: self.tag_agenda.propagate(origin),
            theme: self.theme.propagate(origin),
            track_download_access: self.track_download_access.propagate(origin),
            track_download_formats: self.track_download_formats.propagate(origin),
            track_extra_downloads: self.track_extra_downloads.propagate(origin),
            track_price: self.track_price.propagate(origin),
            track_numbering: self.track_numbering.propagate(origin),
            unlock_info: self.unlock_info.propagate(origin)
        }
    }

    pub fn read_dir<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        fair_dir: FairDir,
        processing: &Processing<R>,
        propagation: Propagation
    ) -> Result<Arc<CatalogGroup>, io::Error> {
        let source_dir = fair_dir.source_dir(context);

        let mut catalog_group = CatalogGroup::new(propagation, source_dir.clone());

        // TODO: Here and elseswhere clean up/merge "defaults" vs "group"
        // manifest terminology/model.
        if let Some(defaults_manifest) = &fair_dir.defaults_manifest {
            info!("Reading catalog group manifest {}", defaults_manifest.display());

            read_catalog_group_manifest(
                cache,
                context,
                &mut catalog_group,
                &fair_dir.path,
                defaults_manifest
            )?;
        }

        for dir_path in &fair_dir.dirs {
            let catalog_subdir = CatalogSubdir::read(
                cache,
                context,
                dir_path,
                processing,
                catalog_group.propagate(&Origin::CatalogGroup(source_dir.clone()))
            )?;

            catalog_group.dirs.push(catalog_subdir);
        }

        Ok(Arc::new(catalog_group))
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_dir: &SourceDir
    ) -> Result<(), io::Error> {
        if source_dir.is_direct_descendant_of(&self.source_dir) {
            // Add/replace a direct descendant of the catalog group dir

            let path = context.catalog_dir.join(source_dir.filesystem_relative());

            let catalog_subdir_new = CatalogSubdir::read(
                cache,
                context,
                &path,
                processing,
                self.propagate(&Origin::CatalogGroup(self.source_dir.clone()))
            )?;

            if let Some(catalog_subdir) = self.dirs
                .iter_mut()
                .find(|catalog_subdir| catalog_subdir.source_dir() == source_dir)
            {
                *catalog_subdir = catalog_subdir_new;
            } else {
                self.dirs.push(catalog_subdir_new);
            }
        } else {
            // Update a deeper descendant of the catalog group dir
            if let Some(catalog_subdir) = self.dirs
                .iter_mut()
                .find(|catalog_subdir| source_dir.starts_with(catalog_subdir.source_dir()))
            {
                catalog_subdir.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_dir
                )?;
            }
        }

        Ok(())
    }
}
