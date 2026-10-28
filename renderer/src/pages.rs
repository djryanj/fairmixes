// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod artist;
mod catalog;
mod multitrack;
mod multitrack_album;
mod multitrack_download;
mod multitrack_embed_codes;
mod multitrack_embed;
mod multitrack_podcast;
mod multitrack_purchase;
mod multitrack_unlock;
mod subscribe;
mod track_download;
mod track_embed_codes;
mod track_embed;
mod track_purchase;
mod track;
mod track_unlock;

pub use artist::{artist_html, artist_opengraph_metadata};
pub use catalog::{catalog_html, catalog_opengraph_metadata};
pub use multitrack::multitrack_opengraph_metadata;
pub use multitrack_album::multitrack_album_html;
pub use multitrack_download::multitrack_download_html;
pub use multitrack_embed_codes::multitrack_embed_codes_html;
pub use multitrack_embed::multitrack_embed_html;
pub use multitrack_podcast::multitrack_podcast_html;
pub use multitrack_purchase::multitrack_purchase_html;
pub use multitrack_unlock::multitrack_unlock_html;
pub use subscribe::subscribe_html;
pub use track_download::track_download_html;
pub use track_embed_codes::track_embed_codes_html;
pub use track_embed::track_embed_html;
pub use track_purchase::track_purchase_html;
pub use track::{track_html, track_opengraph_metadata};
pub use track_unlock::track_unlock_html;
