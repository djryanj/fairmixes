// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ProcMultitrack,
    ProcSite,
    SiteUrl
};

use crate::OpenGraphMeta;
use crate::cover_opengraph_image;
use crate::paths::{
    index_url,
    page_index_url,
    page_prefix
};

pub fn multitrack_opengraph_metadata(
    base_url: &SiteUrl,
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> OpenGraphMeta {
    let multitrack_url = if multitrack.homepage {
        index_url(base_url, site)
    } else {
        page_index_url(
            base_url,
            &multitrack.permalink,
            site
        )
    };

    let mut meta = OpenGraphMeta::new(multitrack.title.clone(), multitrack_url);

    if let Some(synopsis) = &multitrack.synopsis {
        meta.description(synopsis);
    }

    if let Some(cover) = &multitrack.cover {
        let absolute_multitrack_prefix = page_prefix(base_url, &multitrack.permalink);
        let opengraph_image = cover_opengraph_image(cover, &absolute_multitrack_prefix);

        meta.image(opengraph_image);

        if let Some(description) = &cover.description {
            meta.image_alt(description);
        }
    }

    meta
}
