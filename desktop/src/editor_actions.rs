// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod add_tracks_from_audio_files;
mod build;
mod create_artist;
mod create_catalog;
mod create_multitrack;
mod create_release_from_audio_files;
mod create_release_from_directory;
mod create_track;
mod delete;
mod dispatch;
mod flat_navigation_toggle_folding;
mod font_size;
mod preprocess;
mod show_about;
mod tree_navigation_toggle_folding;
mod view;
mod view_dashboard;

pub use add_tracks_from_audio_files::bind_add_tracks_from_audio_files;
pub use build::bind_build;
pub use create_artist::bind_create_artist;
pub use create_catalog::bind_create_catalog;
pub use create_multitrack::bind_create_multitrack;
pub use create_release_from_audio_files::bind_create_release_from_audio_files;
pub use create_release_from_directory::bind_create_release_from_directory;
pub use create_track::bind_create_track;
pub use delete::bind_delete;
pub use dispatch::bind_dispatch;
pub use flat_navigation_toggle_folding::bind_flat_navigation_toggle_folding;
pub use font_size::bind_font_size_callbacks;
pub use preprocess::bind_preprocess;
pub use show_about::bind_show_about;
pub use tree_navigation_toggle_folding::bind_tree_navigation_toggle_folding;
pub use view::bind_view;
pub use view_dashboard::bind_view_dashboard;
