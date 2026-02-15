// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ProcArtistImage,
    ProcArtistImageAsset,
    ProcCatalog,
    ProcCover,
    ProcCoverAsset
};
use faircamp_util::html_escape_inside_attribute;

use crate::paths::{
    artist_image_target_filename,
    cover_image_target_filename
};

pub struct OpenGraphImage {
    pub height: u32,
    pub url: String,
    pub width: u32
}

/// For the Open Graph specification see https://ogp.me/
pub struct OpenGraphMeta {
    description: Option<String>,
    image: Option<OpenGraphImage>,
    image_alt: Option<String>,
    title: String,
    url: String
}

// Returns the best suited asset for usage in opengraph-based link
// previews.
pub fn artist_opengraph_asset(artist_image: &ProcArtistImage) -> &ProcArtistImageAsset {
    if let Some(fluid_max_960) = &artist_image.fluid_max_960 {
        fluid_max_960
    } else if let Some(fixed_max_640) = &artist_image.fixed_max_640 {
        fixed_max_640
    } else if let Some(fixed_max_480) = &artist_image.fixed_max_480 {
        fixed_max_480
    } else {
        &artist_image.fixed_max_320
    }
}

pub fn artist_opengraph_image(artist_image: &ProcArtistImage, url_prefix: &str) -> OpenGraphImage {
    let artist_asset = artist_opengraph_asset(artist_image);

    let filename = artist_image_target_filename(
        artist_asset,
        &artist_image.content_hash
    );
    let height = artist_asset.height;
    let width = artist_asset.width;

    let url = format!("{url_prefix}{filename}");

    OpenGraphImage {
        height,
        url,
        width
    }
}

// Returns the best suited asset for usage in opengraph-based link
// previews.
pub fn cover_opengraph_asset(cover: &ProcCover) -> &ProcCoverAsset {
    if let Some(max_800) = &cover.max_800 {
        max_800
    } else if let Some(max_480) = &cover.max_480 {
        max_480
    } else if let Some(max_320) = &cover.max_320 {
        max_320
    } else {
        &cover.max_160
    }
}

pub fn cover_opengraph_image(
    cover: &ProcCover,
    url_prefix: &str
) -> OpenGraphImage {
    let cover_asset = cover_opengraph_asset(cover);

    let filename = cover_image_target_filename(cover_asset, &cover.content_hash);
    let height = cover_asset.edge_size;
    let width = cover_asset.edge_size;

    let url = format!("{url_prefix}{filename}");

    OpenGraphImage {
        height,
        url,
        width
    }
}

impl OpenGraphMeta {
    pub fn description(&mut self, description: &str) {
        self.description = Some(description.to_string());
    }

    pub fn image(&mut self, image: OpenGraphImage) {
        self.image = Some(image);
    }

    pub fn image_alt(&mut self, description: &str) {
        self.image_alt = Some(description.to_string());
    }

    pub fn new(title: String, url: String) -> OpenGraphMeta {
        OpenGraphMeta {
            description: None,
            image: None,
            image_alt: None,
            title,
            url
        }
    }

    pub fn tags(
        &self,
        catalog: &ProcCatalog,
        language_code: &str
    ) -> String {
        let mut tags = Vec::new();

        if let Some(description) = &self.description {
            let description_escaped = html_escape_inside_attribute(description);
            tags.push(format!(r#"<meta property="og:description" content="{description_escaped}"/>"#));
        }

        if let Some(image) = &self.image {
            let height = &image.height;
            let url = &image.url;
            let width = &image.width;

            tags.push(format!(r#"<meta property="og:image" content="{url}"/>"#));
            tags.push(format!(r#"<meta property="og:image:height" content="{height}"/>"#));
            tags.push(format!(r#"<meta property="og:image:width" content="{width}"/>"#));
        }

        if let Some(image_alt) = &self.image_alt {
            let image_alt_escaped = html_escape_inside_attribute(image_alt);
            tags.push(format!(r#"<meta property="og:image:alt" content="{image_alt_escaped}"/>"#));
        }

        tags.push(format!(r#"<meta property="og:locale" content="{language_code}"/>"#));

        let site_name_escaped = html_escape_inside_attribute(&catalog.title);
        tags.push(format!(r#"<meta property="og:site_name" content="{site_name_escaped}"/>"#));

        let title_escaped = html_escape_inside_attribute(&self.title);
        tags.push(format!(r#"<meta property="og:title" content="{title_escaped}"/>"#));

        tags.push(String::from(r#"<meta property="og:type" content="website"/>"#));
        tags.push(format!(r#"<meta property="og:url" content="{}"/>"#, self.url));

        tags.join("\n")
    }
}
