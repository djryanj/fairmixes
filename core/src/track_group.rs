// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use log::info;

use faircamp_util::ffs;

use crate::{
    Cache,
    Context,
    DerivedScope,
    FairDir,
    Manifest,
    Origin,
    Processing,
    MultitrackSubdir,
    Reporter,
    Scope,
    SiteCheck,
    SourcePath,
    TrackDefaultChains,
    TrackDefaults,
    UnrecognizedSettingError,
    UpdateError
};

#[derive(Clone, Debug)]
pub struct TrackGroup {
    // TODO: The multitrack defaults are currently not passed to the tracks, because 99%
    // they don't apply, with one possible exception to revisit:
    // There might be one case for this after all, e.g. for setting the
    // "album title" (for the tag that we write) for an audio file for a stand-alone track.
    // (as in: The track title might not be the album title for a stand-alone track ...
    // although that is not necessarily something we need to cover of course)
    // Later update: Actually we found this is desirable after all (see comments elsewhere)
    // because it makes it more user-friendly to be relaxed about letting some "multitrack defaults"
    // also apply to tracks, rather than being strict and unhelpful with the interpretation of some
    // settings.
    pub default_chains: TrackDefaultChains,
    pub dirs: Vec<MultitrackSubdir>,
    pub manifest: Manifest<TrackDefaults>,
    pub source_path: SourcePath,
}

impl TrackGroup {
    fn apply_manifest(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        if let Ok(document) = self.manifest.read(content) {
            let allowed_scopes = [DerivedScope::explicit(Scope::Track)];

            let dir = context.site_dir.join(self.source_path.filesystem_relative());

            for element in document.elements() {
                // TODO: Technically there should be no local scope at all here (!) - follow up?
                let (key, scope) = DerivedScope::extract(element.key(), Scope::Multitrack);

                let result = match *scope {
                    Scope::Artist |
                    Scope::Catalog |
                    Scope::Multitrack |
                    Scope::Site |
                    Scope::Universal => {
                        let error = UnrecognizedSettingError::bad_scope(allowed_scopes.to_vec());
                        Err(error)
                    }
                    Scope::Track => {
                        self.manifest.settings.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                };

                if let Err(error) = result {
                    self.manifest.register_unrecognized(
                        element,
                        error,
                        key,
                        scope
                    );
                }
            }
        }
    }

    pub fn check(&self, site_check: &mut SiteCheck) {
        self.manifest.check(
            site_check,
            &self.source_path.join_file("defaults.eno")
        );

        for multitrack_subdir in &self.dirs {
            multitrack_subdir.check(site_check);
        }
    }

    pub fn dir_name(&self) -> &str {
        self.source_path.final_dir_unchecked()
    }

    pub fn local_error_count(&self) -> usize {
        let mut count = 0;
        self.manifest.count_errors(&mut count);
        count
    }

    pub fn manifest_path(&self, context: &Context) -> PathBuf {
        context.site_dir
            .join(self.source_path.filesystem_relative())
            .join("defaults.eno")
    }

    pub fn new(
        default_chains: TrackDefaultChains,
        source_path: SourcePath
    ) -> TrackGroup {
        let manifest = Manifest::new(TrackDefaults::new());

        TrackGroup {
            default_chains,
            dirs: Vec::new(),
            manifest,
            source_path
        }
    }

    pub fn outgoing_default_chains(&self) -> TrackDefaultChains {
        let settings = &self.manifest.settings;

        let origin = Origin::TrackGroup(self.source_path.clone());

        let mut track_default_chains = self.default_chains.clone();

        track_default_chains.push_track_defaults(settings, &origin);

        track_default_chains
    }

    pub fn propagate_default_chains(
        &mut self,
        incoming_default_chains: Option<&TrackDefaultChains>
    ) {
        if let Some(incoming_default_chains) = incoming_default_chains {
            self.default_chains = incoming_default_chains.clone();
        }

        let outgoing_default_chains = self.outgoing_default_chains();

        for dir_mut in self.dirs.iter_mut() {
            dir_mut.propagate_default_chains(&outgoing_default_chains);
        }
    }

    pub fn read_dir<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        default_chains: TrackDefaultChains,
        fair_dir: FairDir,
        processing: &Processing<R>
    ) -> Result<Arc<TrackGroup>, ffs::Error> {
        let source_path = fair_dir.source_path(context);

        let mut track_group = TrackGroup::new(
            default_chains,
            source_path
        );

        if let Some(defaults_manifest) = &fair_dir.defaults_manifest {
            info!("Reading defaults manifest {}", defaults_manifest.display());

            let manifest_content = ffs::read_to_string(defaults_manifest)?;

            track_group.apply_manifest(
                cache,
                manifest_content,
                context
            );
        }

        for dir_path in &fair_dir.dirs {
            let multitrack_subdir = MultitrackSubdir::read(
                cache,
                context,
                dir_path,
                processing,
                track_group.outgoing_default_chains()
            )?;

            track_group.dirs.push(multitrack_subdir);
        }

        Ok(Arc::new(track_group))
    }

    /// Regenerates the in-memory content (= stored eno markup) of the
    /// manifest, but notably does not write the manifest file to disk.
    pub fn regenerate_manifest_in_memory(&mut self) -> Result<(), UpdateError> {
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        self.manifest.regenerate();

        Ok(())
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), ffs::Error> {
        if source_path.is_direct_descendant_of(&self.source_path) {
            // Add/replace a direct descendant of the multitrack group dir

            let path = context.site_dir.join(source_path.filesystem_relative());

            let multitrack_subdir_new = MultitrackSubdir::read(
                cache,
                context,
                &path,
                processing,
                self.outgoing_default_chains()
            ).unwrap();

            if let Some(multitrack_subdir) = self.dirs
                .iter_mut()
                .find(|multitrack_subdir| multitrack_subdir.source_path() == source_path)
            {
                *multitrack_subdir = multitrack_subdir_new;
            } else {
                self.dirs.push(multitrack_subdir_new);
            }
        } else {
            // Update a deeper descendant of the multitrack group dir

            if let Some(multitrack_subdir) = self.dirs
                .iter_mut()
                .find(|multitrack_subdir| source_path.starts_with(multitrack_subdir.source_path()))
            {
                multitrack_subdir.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_path
                )?;
            }
        }

        Ok(())
    }

    /// Resets and reloads the manifest from the passed content string in
    /// memory only - this notably does not write the manifest file to disk.
    pub fn update_manifest_in_memory(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        self.manifest = Manifest::new(TrackDefaults::new());

        self.apply_manifest(
            cache,
            content,
            context
        );
    }

    /// Generates a version of the manifest that replaces the given
    /// unrecognized setting with new content, then reloads the manifest from
    /// it - this notably does not write the manifest file to disk.
    pub fn update_unrecognized_setting(
        &mut self,
        cache: &Mutex<Cache>,
        content: &str,
        context: &Context,
        index: usize
    ) {
        let altered_manifest = self.manifest.generate_with_altered_unrecognized_setting(
            content,
            index
        );

        self.manifest = Manifest::new(TrackDefaults::new());

        self.apply_manifest(
            cache,
            altered_manifest,
            context
        );
    }

    /// Writes the manifest to disk using the latest loaded (or re-generated)
    /// content of the manifest
    pub fn write_manifest_to_disk(
        &self,
        context: &Context
    ) -> Result<(), ffs::Error> {
        let manifest_path = self.manifest_path(context);

        self.manifest.write_to_disk(&manifest_path)
    }
}
