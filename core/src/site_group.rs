// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use log::info;

use crate::{
    Cache,
    Context,
    DerivedScope,
    Emitter,
    Error,
    FairDir,
    Manifest,
    NoLocals,
    Origin,
    Processing,
    Reporter,
    Scope,
    SiteDefaultChains,
    SiteDefaults,
    SiteSubdir,
    SourcePath,
    UnrecognizedOptionError,
    UpdateError
};

#[derive(Clone, Debug)]
pub struct SiteGroup {
    pub default_chains: SiteDefaultChains,
    pub dirs: Vec<SiteSubdir>,
    pub manifest: Manifest<SiteDefaults, NoLocals>,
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
                let (key, scope) = DerivedScope::extract(element.key(), Scope::Multitrack);

                let result = match *scope {
                    Scope::Artist => {
                        self.manifest.defaults.artist.read(
                            cache,
                            context,
                            &dir,
                            &**element,
                            key
                        )
                    }
                    Scope::Catalog => {
                        self.manifest.defaults.catalog.read(
                            cache,
                            context,
                            &dir,
                            &**element,
                            key
                        )
                    }
                    Scope::Global => {
                        todo!()
                    }
                    Scope::Multitrack => {
                        self.manifest.defaults.multitrack.read(
                            cache,
                            context,
                            &dir,
                            &**element,
                            key
                        )
                    }
                    Scope::Site => {
                        let error = UnrecognizedOptionError::bad_scope(allowed_scopes.to_vec());
                        Err(error)
                    }
                    Scope::Track => {
                        self.manifest.defaults.track.read(
                            cache,
                            context,
                            &dir,
                            &**element,
                            key
                        )
                    }
                };

                if let Err(error) = result {
                    self.manifest.register_invalid(
                        &**element,
                        error,
                        key,
                        scope
                    );
                }
            }
        }
    }

    pub fn collect_errors(&self, errors: &mut Vec<Error>) {
        self.manifest.collect_errors(errors, &self.source_path.join_file("defaults.eno"));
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
        let manifest = Manifest::new(SiteDefaults::new(), NoLocals);

        SiteGroup {
            default_chains,
            dirs: Vec::new(),
            manifest,
            source_path
        }
    }

    pub fn outgoing_default_chains(&self) -> SiteDefaultChains {
        self.default_chains.merge(
            &self.manifest.defaults,
            &Origin::SiteGroup(self.source_path.clone())
        )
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
    ) -> Result<Arc<SiteGroup>, io::Error> {
        let source_path = fair_dir.source_path(context);

        let mut site_group = SiteGroup::new(
            site_default_chains,
            source_path.clone()
        );

        // TODO: Here and elsewhere clean up/merge "defaults" vs "group"
        // manifest terminology/model.
        if let Some(defaults_manifest) = &fair_dir.defaults_manifest {
            info!("Reading site group manifest {}", defaults_manifest.display());

            let manifest_content = fs::read_to_string(defaults_manifest)?;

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
    pub fn regenerate_manifest_in_memory(
        &mut self,
        context: &Context
    ) -> Result<(), UpdateError> {
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        let mut emitter = Emitter::new();

        self.manifest.defaults.artist.emit(&mut emitter);
        self.manifest.defaults.catalog.emit(&mut emitter);
        self.manifest.defaults.multitrack.emit(&mut emitter);
        self.manifest.defaults.track.emit(&mut emitter);
        self.manifest.emit_comments(&mut emitter);
        self.manifest.emit_invalid_options(&mut emitter);

        self.manifest.content = emitter.emit();

        Ok(())
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), io::Error> {
        if source_path.is_direct_descendant_of(&self.source_path) {
            // Add/replace a direct descendant of the site group dir

            let path = context.site_dir.join(source_path.filesystem_relative());

            let site_subdir_new = SiteSubdir::read(
                cache,
                context,
                &path,
                processing,
                self.manifest.defaults.propagate(&Origin::SiteGroup(self.source_path.clone()))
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
        context: &Context,
    ) {
        self.manifest = Manifest::new(SiteDefaults::new(), NoLocals);

        self.apply_manifest(
            cache,
            content,
            context
        );
    }

    /// Writes the manifest to disk using the latest loaded (or re-generated)
    /// content of the manifest
    pub fn write_manifest_to_disk(
        &self,
        context: &Context
    ) -> Result<(), UpdateError> {
        // TODO: Redundant check as we do not even permit regeneration of the
        // manifest in this case (which precedes this step), but maybe we can
        // change our modeling/abstraction to avoid this question altogether?
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        let manifest_path = self.manifest_path(context);

        self.manifest.write_to_disk(&manifest_path)?;

        Ok(())
    }
}
