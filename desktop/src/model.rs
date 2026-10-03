// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::FilesystemSafeString;

mod artist_data;
mod artist_defaults_data;
mod artist_settings_data;
mod bookmark_data;
mod catalog_data;
mod catalog_defaults_data;
mod catalog_settings_data;
mod dashboard_data;
mod default_chain_link_data;
mod error_data;
mod folding;
mod group_data;
mod id;
mod invalid_dir_data;
mod invalid_option_data;
mod labels_and_values_data;
mod last_build_data;
mod multitrack_data;
mod multitrack_defaults_data;
mod multitrack_settings_data;
mod navigation_data;
mod option_data;
mod origin_data;
mod podcast_settings_data;
mod site_data;
mod site_group_data;
mod site_settings_data;
mod tag_settings_data;
mod theme_settings_data;
mod track_data;
mod track_defaults_data;
mod track_group_data;
mod track_settings_data;
mod unrecognized_setting_data;
mod universal_settings_data;

pub use id::{IdBuilder, IdBuilderWithContext};

// TODO: Would be great to have "Extras" directly in its translated variant, but
// for this we need to access translations, which might be a whole lot of
// work. Also applies for more_label.
pub fn default_extras_label() -> FilesystemSafeString {
	FilesystemSafeString::new_unchecked(String::from(r#""Extras" (in your site's language)"#))
}

// TODO: Would be great to have "More" directly in its translated variant, but
// for this we need to access translations, which might be a whole lot of
// work. Also applies for extras_label.
pub fn default_more_label() -> String {
	String::from(r#""More" (in your site's language)"#)
}
