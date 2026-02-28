// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use slint::Weak;

use faircamp_core::{
    Artist,
    Cache,
    Catalog,
    CatalogSubdir,
    Context,
    GetAny,
    Processing,
    Release,
    Reporter,
    SourceDir,
    Track,
    UpdateError
};

use crate::{
    CatalogData,
    SiteWindow
};
use crate::site_tree;

pub struct GuiContext<R: Reporter + Send> {
    pub cache: Mutex<Cache>,
    catalog: Mutex<Arc<Catalog>>,
    pub context: Context,
    pub processing: Processing<R>,
    site_window_weak: Weak<SiteWindow>
}

impl<R: Reporter> GuiContext<R> {
    /// Briefly acquires exclusive access to the catalog mutex to return a
    /// freely movable/usable reference to the catalog
    pub fn catalog_ref(&self) -> Arc<Catalog> {
        self.catalog.lock().unwrap().clone()
    }

    /// Returns a mutable [Catalog] clone of the site tree root, allowing to
    /// build an updated version of the site tree (without keeping a lock on
    /// it in the meanwhile) that can later be commited by replacing the
    /// `Arc<Catalog>` contained within [GuiContext].
    pub fn get_catalog_mut(&self) -> Catalog {
        (**(self.catalog.lock().unwrap())).clone()
    }

    pub fn get_any(&self, source_dir: &SourceDir) -> Option<GetAny> {
        let catalog = self.catalog_ref();

        if source_dir.is_root_path() {
            Some(GetAny::Catalog(catalog))
        } else {
            catalog.get_any(source_dir)
        }
    }

    pub fn new(
        cache: Mutex<Cache>,
        catalog: Arc<Catalog>,
        context: Context,
        processing: Processing<R>,
        site_window_weak: Weak<SiteWindow>
    ) -> GuiContext<R> {
        let catalog = Mutex::new(catalog);

        GuiContext {
            cache,
            catalog,
            context,
            processing,
            site_window_weak
        }
    }

    /// Replace the immutable `Arc<Catalog>`, updating the site tree to a new
    /// version.
    pub fn replace_catalog(&self, catalog_new: Catalog) {
        *self.catalog.lock().unwrap() = Arc::new(catalog_new);
    }

    pub fn update_artist(
        &self,
        mutation: &mut impl FnMut(&mut Artist) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Result<(), UpdateError> {
        let mut catalog_mut = self.get_catalog_mut();

        for catalog_subdir in catalog_mut.dirs.iter_mut() {
            if let Some(update) = catalog_subdir.update_artist(mutation, source_dir) {
                self.replace_catalog(catalog_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    // We expect a folder here always (as passed path).
    pub fn update_from_filesystem(&self, path: PathBuf) {
        dbg!("update_from_filesystem for ...");
        dbg!(&path);

        // TODO: Do we need to (dunce::)canonicalize the path (as we do with
        // context.catalog_dir?) to avoid edge-casey mismatches?
        let source_dir = SourceDir::from_absolute_path(&self.context, &path);

        let catalog_new = if source_dir.is_root_path() {
            // TODO: Handle error instead of unwrap-ing (probably popup
            // with recommendation to restart)
            Catalog::read(
                &self.cache,
                &self.context,
                &self.processing
            ).unwrap()
        } else {
            let mut catalog_mut = self.get_catalog_mut();

            if source_dir.is_direct_descendant_of(&SourceDir::root_path()) {
                // Add/replace direct subdir

                let catalog_subdir_new = {
                    // TODO: Handle error instead of unwrap-ing (probably popup
                    // with recommendation to restart)
                    CatalogSubdir::read(
                        &self.cache,
                        &self.context,
                        &self.context.catalog_dir.join(source_dir.filesystem_relative()),
                        &self.processing,
                        catalog_mut.propagate()
                    ).unwrap()
                };

                if let Some(index) = catalog_mut.dirs
                    .iter()
                    .position(|catalog_subdir| *catalog_subdir.source_dir() == source_dir)
                {
                    catalog_mut.dirs[index] = catalog_subdir_new;
                } else {
                    catalog_mut.dirs.push(catalog_subdir_new);
                }
            } else {
                // Update deeper down

                if let Some(catalog_subdir_mut) = catalog_mut.dirs
                    .iter_mut()
                    .find(|catalog_subdir| source_dir.starts_with(catalog_subdir.source_dir()))
                {
                    catalog_subdir_mut.update_descendant_from_filesystem(
                        &self.cache,
                        &self.context,
                        &self.processing,
                        &source_dir
                    );
                } else {
                    // Update occured in a subdir of a dir we don't even know
                    // about, it's unclear how this would even come about, so
                    // we can probably ignore it (likely an unreachable
                    // condition)
                }
            }

            catalog_mut
        };

        self.replace_catalog(catalog_new);
    }

    pub fn update_release(
        &self,
        mutation: &mut impl FnMut(&mut Release) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Result<(), UpdateError> {
        let mut catalog_mut = self.get_catalog_mut();

        for catalog_subdir in catalog_mut.dirs.iter_mut() {
            if let Some(update) = catalog_subdir.update_release(mutation, source_dir) {
                self.replace_catalog(catalog_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    pub fn update_track(
        &self,
        mutation: &mut impl FnMut(&mut Track) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Result<(), UpdateError> {
        let mut catalog_mut = self.get_catalog_mut();

        for catalog_subdir in catalog_mut.dirs.iter_mut() {
            if let Some(update) = catalog_subdir.update_track(mutation, source_dir) {
                self.replace_catalog(catalog_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    pub fn update_ui(&self) {
        let site_window_weak_moving = self.site_window_weak.clone();

        let catalog = self.catalog_ref();

        let catalog_data_outer = {
            let base_url = catalog.base_url
                .as_ref()
                .map(|base_url| base_url.with_trailing_slash.as_str())
                .unwrap_or("")
                .into();

            let clean_urls = catalog.clean_urls;

            let title = catalog.title
                .as_ref()
                .map(|title| title.as_str())
                .unwrap_or("")
                .into();

            CatalogData {
                base_url,
                clean_urls,
                title
            }
        };


        slint::invoke_from_event_loop(move || {
            let site_window = site_window_weak_moving.unwrap();

            let site_tree_data = site_tree(&catalog);

            site_window.set_catalog(catalog_data_outer);
            site_window.set_site_tree(site_tree_data);
        });
    }
}
