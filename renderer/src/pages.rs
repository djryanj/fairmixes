// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod artist;
mod image_descriptions;
mod index;
mod release_download;
mod release_embed_codes;
mod release_embed;
mod release_purchase;
mod release;
mod release_unlock;
mod subscribe;
mod track_download;
mod track_embed_codes;
mod track_embed;
mod track_purchase;
mod track;
mod track_unlock;

pub use artist::artist_html;
pub use image_descriptions::image_descriptions_html;
pub use index::index_html;
pub use release_download::release_download_html;
pub use release_embed_codes::release_embed_codes_html;
pub use release_embed::release_embed_html;
pub use release_purchase::release_purchase_html;
pub use release::release_html;
pub use release_unlock::release_unlock_html;
pub use subscribe::subscribe_html;
pub use track_download::track_download_html;
pub use track_embed_codes::track_embed_codes_html;
pub use track_embed::track_embed_html;
pub use track_purchase::track_purchase_html;
pub use track::track_html;
pub use track_unlock::track_unlock_html;
