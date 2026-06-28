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
    Reporter,
    Scope,
    SiteCheck,
    SiteDefaultChains,
    SiteSubdir,
    SourcePath,
    UnrecognizedSettingError,
    UpdateError
};

mod site_group_manifest;

use site_group_manifest::SiteGroupManifest;

#[derive(Clone, Debug)]
pub struct SiteGroup {
    pub default_chains: SiteDefaultChains,
    pub dirs: Vec<SiteSubdir>,
    pub manifest: Manifest<SiteGroupManifest>,
    pub source_path: SourcePath
}

impl SiteGroup {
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
                let (key, scope) = DerivedScope::extract(element.key(), Scope::Site);

                let result = match *scope {
                    Scope::Artist => {
                        self.manifest.settings.artist.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                    Scope::Catalog => {
                        self.manifest.settings.catalog.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                    Scope::Multitrack => {
                        self.manifest.settings.multitrack.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                    Scope::Site => {
                        let error = UnrecognizedSettingError::bad_scope(allowed_scopes.to_vec());
                        Err(error)
                    }
                    Scope::Track => {
                        self.manifest.settings.track.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                    Scope::Universal => {
                        self.manifest.settings.universal.read(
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

        for site_subdir in &self.dirs {
            site_subdir.check(site_check);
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
        default_chains: SiteDefaultChains,
        source_path: SourcePath
    ) -> SiteGroup {
        let manifest = Manifest::new(SiteGroupManifest::new());

        SiteGroup {
            default_chains,
            dirs: Vec::new(),
            manifest,
            source_path
        }
    }

    pub fn outgoing_default_chains(&self) -> SiteDefaultChains {
        let settings = &self.manifest.settings;

        let origin = Origin::SiteGroup(self.source_path.clone());

        let mut site_default_chains = self.default_chains.clone();

        // Order is crucial here: Universal defaults form the base, but they
        // are superseded by specific defaults (artist, catalog, etc.)

        site_default_chains.push_universal_defaults(&settings.universal, &origin);

        site_default_chains.artist.push_artist_defaults(&settings.artist, &origin);
        site_default_chains.catalog.push_catalog_defaults(&settings.catalog, &origin);
        site_default_chains.multitrack.push_multitrack_defaults(&settings.multitrack, &origin);
        site_default_chains.track.push_track_defaults(&settings.track, &origin);

        site_default_chains
    }

    pub fn propagate_default_chains(
        &mut self,
        incoming_default_chains: Option<&SiteDefaultChains>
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
        fair_dir: FairDir,
        processing: &Processing<R>,
        site_default_chains: SiteDefaultChains
    ) -> Result<Arc<SiteGroup>, ffs::Error> {
        let source_path = fair_dir.source_path(context);

        let mut site_group = SiteGroup::new(
            site_default_chains,
            source_path.clone()
        );

        // TODO: Here and elsewhere clean up/merge "defaults" vs "group"
        // manifest terminology/model.
        if let Some(defaults_manifest) = &fair_dir.defaults_manifest {
            info!("Reading site group manifest {}", defaults_manifest.display());

            let manifest_content = ffs::read_to_string(defaults_manifest)?;

            site_group.apply_manifest(
                cache,
                manifest_content,
                context
            );
        }

        for dir_path in &fair_dir.dirs {
            let site_subdir = SiteSubdir::read(
                cache,
                context,
                dir_path,
                processing,
                site_group.outgoing_default_chains()
            )?;

            site_group.dirs.push(site_subdir);
        }

        Ok(Arc::new(site_group))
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
            // Add/replace a direct descendant of the site group dir

            let path = context.site_dir.join(source_path.filesystem_relative());

            let site_subdir_new = SiteSubdir::read(
                cache,
                context,
                &path,
                processing,
                self.outgoing_default_chains()
            )?;

            if let Some(site_subdir) = self.dirs
                .iter_mut()
                .find(|site_subdir| site_subdir.source_path() == source_path)
            {
                *site_subdir = site_subdir_new;
            } else {
                self.dirs.push(site_subdir_new);
            }
        } else {
            // Update a deeper descendant of the site group dir
            if let Some(site_subdir) = self.dirs
                .iter_mut()
                .find(|site_subdir| source_path.starts_with(site_subdir.source_path()))
            {
                site_subdir.update_descendant_from_filesystem(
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
        self.manifest = Manifest::new(SiteGroupManifest::new());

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

        self.manifest = Manifest::new(SiteGroupManifest::new());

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
