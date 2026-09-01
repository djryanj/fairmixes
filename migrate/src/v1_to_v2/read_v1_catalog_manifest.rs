// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use enolib::DocumentNode;
use indoc::{formatdoc, indoc};

use faircamp_util::ffs;

use super::{Migration, V2Manifest};
use super::assign_dir_name;

impl Migration {
    /// Migrate a v1 catalog.eno manifest located at the root of the v1 catalog directory
    pub(super) fn read_v1_catalog_manifest(
        &mut self,
        used_file_names: &mut HashSet<String>,
        v1_catalog_manifest_path: &Path
    ) -> Result<(), ffs::Error> {
        let content = ffs::read_to_string(&v1_catalog_manifest_path)?;

        let mut opengraph_setting_encountered = false;

        let proposed_dir_name = "Homepage";
        let assigned_dir_name = assign_dir_name(proposed_dir_name, used_file_names);

        let mut v2_catalog_manifest = V2Manifest::new("catalog.eno", Path::new(&assigned_dir_name));

        match enolib::parse(&content) {
            Ok(document) => {
                for document_node in document.nodes() {
                    match document_node {
                        DocumentNode::Comment(comment) => {
                            self.v2_site_manifest.other.push(comment.snippet_with_options(&enolib::TextPrinter, false));
                        }
                        DocumentNode::Element(element) => {
                            match element.key() {
                                "artist" => {
                                    let mut external_page = None;
                                    let mut false_aliases = Vec::new();
                                    let mut name = None;
                                    let mut permalink = None;

                                    if let Some(attributes) = element.attributes() {
                                        for attribute in attributes {
                                            if let Some(value) = attribute.value() {
                                                match attribute.key() {
                                                    "alias" => {
                                                        false_aliases.push(value);
                                                    }
                                                    "external_page" => {
                                                        external_page = Some(value);
                                                    }
                                                    "name" => {
                                                        name = Some(value);
                                                    }
                                                    "permalink" => {
                                                        permalink = Some(value);
                                                    }
                                                    _ => {
                                                        let key = attribute.key();
                                                        self.event(format!("Skipping unsupported artist key {key}"));
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    let mut v2_artist_manifest = V2Manifest::new("placeholder.eno", Path::new("Placeholder"));

                                    if let Some(external_page) = external_page {
                                        let setting = format!("external_page: {external_page}");
                                        v2_artist_manifest.other.push(setting);
                                    }

                                    if !false_aliases.is_empty() {
                                        let false_aliases = false_aliases
                                            .iter()
                                            .map(|false_alias| format!("- {false_alias}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("false_aliases:\n{false_aliases}");

                                        v2_artist_manifest.other.push(setting);
                                    }

                                    if let Some(name) = name {
                                        let setting = format!("name: {name}");
                                        v2_artist_manifest.other.push(setting);
                                    }

                                    if let Some(permalink) = permalink {
                                        let setting = format!("permalink: {permalink}\n");
                                        v2_artist_manifest.other.push(setting);
                                    }

                                    let proposed_dir_name = name
                                        .as_deref()
                                        .unwrap_or("Root Artist");

                                    let assigned_dir_name = assign_dir_name(proposed_dir_name, used_file_names);

                                    v2_artist_manifest.v2_site_path = PathBuf::from(format!("{assigned_dir_name}/artist.eno"));

                                    self.v2_manifests.push(v2_artist_manifest);
                                }
                                "base_url" => {
                                    self.v2_site_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "cache_optimization" => {
                                    self.v2_site_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "copy_link" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("*.copy_link: {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "download_code" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("*.download_codes:\n- {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "download_codes" => {
                                    if let Some(values) = element.item_values() {
                                        let download_codes = values
                                            .map(|value| format!("- {value}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("*.download_codes:\n{download_codes}");

                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "embedding" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("*.embedding: {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "faircamp_signature" => {
                                    if let Some("disabled") = element.value() {
                                        let setting = format!("disable_faircamp_signature");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "favicon" => {
                                    if let Some(value) = element.value() {
                                        if value == "none" {
                                            let setting = format!("disable_favicon");
                                            self.v2_site_manifest.other.push(setting);
                                        } else {
                                            let location = format!("{} (Line {})", v1_catalog_manifest_path.display(), element.line_number());
                                            let message = indoc!("
                                                [HEADS UP] Your custom favicon has been automatically migrated to use the site.assets and site.metadata settings

                                                (The favicon setting is now only a disable_favicon toggle)

                                                Documentation links:
                                                - site.assets – https://faircamp.org/docs/2.0.0/reference/site/index.html#site.assets
                                                - site.metadata – https://faircamp.org/docs/2.0.0/reference/site/index.html#site.metadata
                                                - site.disable_favicon – https://faircamp.org/docs/2.0.0/reference/site/index.html#site.disable_favicon
                                            ");

                                            self.event_with_location(location, message);

                                            // Evaluates to href="{{example.xyz}}" (double curly braces
                                            // as required for dynamic replacement by the metadata option)
                                            let metadata = format!(r#"<link href="{{{{{value}}}}}" rel="icon">"#);

                                            self.v2_site_manifest.assets.push(value.to_string());
                                            self.v2_site_manifest.metadata.push(metadata);
                                        }
                                    }
                                }
                                "feature_support_artists" => {
                                    let location = format!("{} (Line {})", v1_catalog_manifest_path.display(), element.line_number());
                                    let message = indoc!("
                                        [IMPORTANT] (manual action might be required): feature_support_artists (and artist presentation in general) has been replaced with an explicit, simple approach in 2.0:

                                        All artists that should have their own page must be explicitly declared with
                                        their own artist directory and manifest. Please do this for all artists that
                                        were previously covered by feature_support_artists (if you still would like
                                        them to have their own pages).
                                    ");


                                    self.event_with_location(location, message);
                                }
                                "feeds" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "all" => {
                                                let setting = String::from("catalog.feeds: all");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "atom" => {
                                                let setting = String::from("catalog.feeds:\n- atom");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("catalog.feeds: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "generic_rss" => {
                                                let setting = String::from("catalog.feeds:\n- plain_rss");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "media_rss" => {
                                                let setting = String::from("catalog.feeds:\n- media_rss");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "podcast_rss" => {
                                                let setting = String::from("catalog.feeds: podcast");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            _ => ()
                                        }
                                    } else if let Some(values) = element.item_values() {
                                        let mut items = Vec::new();
                                        for value in values {
                                            match value {
                                                "all" => {
                                                    let setting = String::from("catalog.feeds: all");
                                                    self.v2_site_manifest.other.push(setting);

                                                    items.clear();
                                                    break;
                                                }
                                                "atom" => {
                                                    items.push("atom");
                                                }
                                                "disabled" => {
                                                    let setting = String::from("catalog.feeds: disabled");
                                                    self.v2_site_manifest.other.push(setting);

                                                    items.clear();
                                                    break;
                                                }
                                                "generic_rss" => {
                                                    items.push("plain_rss");
                                                }
                                                "media_rss" => {
                                                    items.push("media_rss");
                                                }
                                                "podcast_rss" => {
                                                    items.push("podcast_rss");
                                                }
                                                _ => ()
                                            }
                                        }

                                        if !items.is_empty() {
                                            let feed_types = items
                                                .iter()
                                                .map(|feed_type| format!("- {feed_type}"))
                                                .collect::<Vec<_>>()
                                                .join("\n");

                                            let setting = format!("feeds:\n{feed_types}");

                                            self.v2_site_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "freeze_download_urls" => {
                                    if let Some(value) = element.value() {
                                        let value = if value == "rotate" { "_rotate" } else { value };
                                        let setting = format!("url_seed: {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "home_image" => {
                                    if let Some(attributes) = element.attributes() {
                                        for attribute in attributes {
                                            if let Some(value) = attribute.value() {
                                                match attribute.key() {
                                                    "file" => {
                                                        if let Some(encoded_value) = self.encode_file_reference(
                                                            v1_catalog_manifest_path,
                                                            value
                                                        ) {
                                                            let setting = format!("image: {encoded_value}");
                                                            v2_catalog_manifest.other.push(setting);
                                                        }
                                                    }
                                                    "description" => {
                                                        let setting = format!("image_description: {value}");
                                                        v2_catalog_manifest.other.push(setting);
                                                    }
                                                    _ => ()
                                                }
                                            }
                                        }
                                    }
                                }
                                "label_mode" => {
                                    let location = format!("{} (Line {})", v1_catalog_manifest_path.display(), element.line_number());
                                    let message = indoc!("
                                        [IMPORTANT] (manual action might be required): label_mode (with its related settings) has been replaced with an explicit, simple approach in 2.0:

                                        All artists that should have their own page must be explicitly declared with
                                        their own artist directory and manifest. Please do this for all artists that
                                        were previously covered by label_mode (if you still would like them to have
                                        their own pages).
                                    ");


                                    self.event_with_location(location, message);
                                }
                                "language" => {
                                    self.v2_site_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "link" => {
                                    if let Some(value) = element.value() {
                                        v2_catalog_manifest.links.push(value.to_string());
                                    } else if let Some(attributes) = element.attributes() {
                                        let mut label = None;
                                        let mut target = None;
                                        let mut verification = None;

                                        for attribute in attributes {
                                            if let Some(value) = attribute.value() {
                                                match attribute.key() {
                                                    "label" => {
                                                        label = Some(value.to_string());
                                                    }
                                                    "url" => {
                                                        target = Some(value.to_string());
                                                    }
                                                    "verification" => {
                                                        if value == "rel-me" {
                                                            verification = Some(false);
                                                        } else if value == "rel-me-hidden" {
                                                            verification = Some(true);
                                                        }
                                                    }
                                                    _ => ()
                                                }
                                            }
                                        }

                                        if let Some(target) = target {
                                            if verification.is_some() {
                                                let location = format!("{} (Line {})", v1_catalog_manifest_path.display(), element.line_number());
                                                let message = formatdoc!("
                                                    [HEADS UP] Your rel-me link to {target} has been automatically migrated to use the site.metadata setting

                                                    (Links have been simplified to just label/target use.)

                                                    Documentation:
                                                    - catalog.links https://faircamp.org/docs/2.0.0/reference/catalog/index.html#catalog.links
                                                    - site.metadata https://faircamp.org/docs/2.0.0/reference/site/index.html#site.metadata
                                                ");

                                                self.event_with_location(location, message);

                                                let metadata = format!(r#"<link href="{target}" rel="me"/>"#);
                                                self.v2_site_manifest.metadata.push(metadata);
                                            }

                                            if !verification.is_some_and(|hidden| hidden) {
                                                let link = if let Some(label) = label {
                                                    format!("{label} {target}")
                                                } else {
                                                    format!("{target}")
                                                };

                                                v2_catalog_manifest.links.push(link);
                                            }
                                        }
                                    }
                                }
                                "m3u" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "catalog" => {
                                                let setting = String::from("m3u: enabled");
                                                v2_catalog_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("*.m3u: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "enabled" => {
                                                let setting = String::from("*.m3u: enabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "releases" => {
                                                let setting = String::from("multitrack.m3u: enabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            _ => ()
                                        }
                                    }
                                }
                                "more" => {
                                    v2_catalog_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "more_label" => {
                                    v2_catalog_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "opengraph" => {
                                    opengraph_setting_encountered = true;

                                    if let Some(value) = element.value() {
                                        match value {
                                            "enabled" => {
                                                let setting = String::from("*.platform_integration: link_previews");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("*.platform_integration: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            _ => ()
                                        }
                                    }
                                }
                                "payment_info" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("-- *.payment_info\n{value}\n-- *.payment_info");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "release_download_access" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "code" => {
                                                let setting = String::from("multitrack.download_access: code");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("multitrack.download_access: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "free" => {
                                                let setting = String::from("multitrack.download_access: free");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "paycurtain" => {
                                                let setting = String::from("multitrack.download_access: paycurtain");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            other if other.starts_with("http://") || other.starts_with("https://") => {
                                                let download_access_setting = String::from("multitrack.download_access: external");
                                                self.v2_site_manifest.other.push(download_access_setting);

                                                let download_links_setting = format!("multitrack.download_links:\n- {other}");
                                                self.v2_site_manifest.other.push(download_links_setting);
                                            }
                                            _ => ()
                                        }
                                    }
                                }
                                "release_downloads" => {
                                    let mut formats = Vec::new();

                                    let mut add_format = |value| {
                                        match value {
                                            "aac" => formats.push("aac"),
                                            "aiff" => formats.push("aiff"),
                                            "alac" => formats.push("alac"),
                                            "flac" => formats.push("flac"),
                                            "mp3" => formats.push("mp3"),
                                            "ogg_vorbis" => formats.push("ogg_vorbis"),
                                            "opus_48" => formats.push("opus_48"),
                                            "opus_96" => formats.push("opus_96"),
                                            "opus" | "opus_128" => formats.push("opus_128"),
                                            "wav" => formats.push("wav"),
                                            _ => ()
                                        }
                                    };

                                    if let Some(value) = element.value() {
                                        add_format(value);
                                    } else if let Some(values) = element.item_values() {
                                        for value in values {
                                            add_format(value);
                                        }
                                    }

                                    if !formats.is_empty() {
                                        let formats = formats
                                            .iter()
                                            .map(|format| format!("- {format}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("multitrack.download_formats:\n{formats}");

                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "release_extras" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "bundled" => {
                                                let setting = String::from("multitrack.extra_downloads: bundled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("multitrack.extra_downloads: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "separate" => {
                                                let setting = String::from("multitrack.extra_downloads: separate");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            _ => ()
                                        }
                                    } else if let Some(values) = element.item_values() {
                                        let mut bundled = false;
                                        let mut separate = false;

                                        for value in values {
                                            match value {
                                                "bundled" => {
                                                    bundled = true;
                                                }
                                                "separate" => {
                                                    separate = true;
                                                }
                                                _ => ()
                                            }
                                        }

                                        if bundled {
                                            if separate {
                                                let setting = String::from("multitrack.extra_downloads: bundled+separate");
                                                self.v2_site_manifest.other.push(setting);
                                            } else {
                                                let setting = String::from("multitrack.extra_downloads: bundled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                        } else if separate {
                                            let setting = String::from("multitrack.extra_downloads: separate");
                                            self.v2_site_manifest.other.push(setting);
                                        } else {
                                            let setting = String::from("multitrack.extra_downloads: disabled");
                                            self.v2_site_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "release_price" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("multitrack.price: {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "rotate_download_urls" => {
                                    let setting = format!("url_seed: rotate");
                                    self.v2_site_manifest.other.push(setting);
                                }
                                "show_support_artists" => {
                                    let location = format!("{} (Line {})", v1_catalog_manifest_path.display(), element.line_number());
                                    let message = indoc!(r#"
                                        [IMPORTANT] (manual action might be required): show_support_artists has been removed in favor of a simple approach:

                                        If all artists of a release should always be shown with it, make them all the
                                        (main/"album") release artists. Conversely: If they aren't as important to be listed
                                        with the release itself, it's probably fine for them to only be listed
                                        alongside their respective tracks. If needed, please add artists to the
                                        (main/"album") artists of releases where show_support_artists previously covered their
                                        presentation (through tags or through faircamp's settings).

                                        Related links:
                                        - multitrack.artists https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.artists
                                        - track.artists https://faircamp.org/docs/2.0.0/reference/track/index.html#track.artists
                                    "#);

                                    self.event_with_location(location, message);
                                }
                                "site_assets" => {
                                    if let Some(values) = element.item_values() {
                                        for value in values {
                                            self.v2_site_manifest.assets.push(value.to_string());
                                        }
                                    }
                                }
                                "site_metadata" => {
                                    if let Some(value) = element.value() {
                                        self.v2_site_manifest.metadata.push(value.to_string());
                                    }
                                }
                                "speed_controls" => {
                                    if let Some(value) = element.value() {
                                        if value == "enabled" || value == "disabled" {
                                            let setting = format!("track.speed_controls: {value}");
                                            self.v2_site_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "streaming_quality" => {
                                    if let Some(value) = element.value() {
                                        if value == "frugal" || value == "standard" {
                                            let setting = format!("track.streaming_quality: {value}");
                                            self.v2_site_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "synopsis" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("-- synopsis\n{value}\n-- synopsis");
                                        v2_catalog_manifest.other.push(setting);
                                    }
                                }
                                "tags" => {
                                    if let Some(value) = element.value() {
                                        if value == "copy" || value == "remove" {
                                            let setting = format!("track.tags: {value}");
                                            self.v2_site_manifest.other.push(setting);
                                        } else if value == "normalize" {
                                            // This is probably not needed in 99% of real life usecases,
                                            // but if someone overrode tags settings in their setup,
                                            // this is the only correct way to handle it
                                            self.v2_site_manifest.other.push(String::from("track.tags: retag"));
                                            self.v2_site_manifest.other.push(String::from("track.tags.album: auto"));
                                            self.v2_site_manifest.other.push(String::from("track.tags.album_artist: auto"));
                                            self.v2_site_manifest.other.push(String::from("track.tags.artist: auto"));
                                            self.v2_site_manifest.other.push(String::from("track.tags.image: omit"));
                                            self.v2_site_manifest.other.push(String::from("track.tags.title: auto"));
                                            self.v2_site_manifest.other.push(String::from("track.tags.track: auto"));
                                        }
                                    } else if let Some(attributes) = element.attributes() {
                                        let mut album = "auto";
                                        let mut album_artist = "auto";
                                        let mut artist = "auto";
                                        let mut image = "omit";
                                        let mut title = "auto";
                                        let mut track = "auto";

                                        for attribute in attributes {
                                            if let Some(value) = attribute.value() {
                                                match attribute.key() {
                                                    "album" => {
                                                        album = match value {
                                                            "copy" => "copy",
                                                            "remove" => "omit",
                                                            "rewrite" => "auto",
                                                            _ => continue
                                                        };
                                                    }
                                                    "album_artist" => {
                                                        album_artist = match value {
                                                            "copy" => "copy",
                                                            "remove" => "omit",
                                                            "rewrite" => "auto",
                                                            _ => continue
                                                        };
                                                    }
                                                    "artist" => {
                                                        artist = match value {
                                                            "copy" => "copy",
                                                            "remove" => "omit",
                                                            "rewrite" => "auto",
                                                            _ => continue
                                                        };
                                                    }
                                                    "image" => {
                                                        image = match value {
                                                            "copy" => "copy",
                                                            "remove" => "omit",
                                                            "rewrite" => "auto",
                                                            _ => continue
                                                        };
                                                    }
                                                    "title" => {
                                                        title = match value {
                                                            "copy" => "copy",
                                                            "remove" => "omit",
                                                            "rewrite" => "auto",
                                                            _ => continue
                                                        };
                                                    }
                                                    "track" => {
                                                        track = match value {
                                                            "copy" => "copy",
                                                            "remove" => "omit",
                                                            "rewrite" => "auto",
                                                            _ => continue
                                                        };
                                                    }
                                                    _ => ()
                                                }
                                            }
                                        }

                                        self.v2_site_manifest.other.push(String::from("track.tags: retag"));
                                        self.v2_site_manifest.other.push(format!("track.tags.album: {album}"));
                                        self.v2_site_manifest.other.push(format!("track.tags.album_artist: {album_artist}"));
                                        self.v2_site_manifest.other.push(format!("track.tags.artist: {artist}"));
                                        self.v2_site_manifest.other.push(format!("track.tags.image: {image}"));
                                        self.v2_site_manifest.other.push(format!("track.tags.title: {title}"));
                                        self.v2_site_manifest.other.push(format!("track.tags.track: {track}"));
                                    }
                                }
                                "theme" => {
                                    let mut theme_mode = "dark";
                                    let mut theme_paint = Vec::new();

                                    if let Some(attributes) = element.attributes() {
                                        for attribute in attributes {
                                            if let Some(value) = attribute.value() {
                                                match attribute.key() {
                                                    "accent_brightening" |
                                                    "accent_chroma" |
                                                    "accent_hue" |
                                                    "background_alpha" |
                                                    "base_chroma" |
                                                    "dynamic_range" |
                                                    "base_hue" => {
                                                        let key = attribute.key();
                                                        theme_paint.push((key, value.to_string()));
                                                    }
                                                    "background_image" => {
                                                        if let Some(encoded_value) = self.encode_file_reference(
                                                            v1_catalog_manifest_path,
                                                            value
                                                        ) {
                                                            let key = attribute.key();
                                                            theme_paint.push((key, encoded_value));
                                                        }
                                                    }
                                                    "base" => {
                                                        if value == "dark" || value == "light" {
                                                            theme_mode = value;
                                                        }
                                                    }
                                                    "cover_generator" => {
                                                        let setting = format!("*.theme.cover_generator: {value}");
                                                        self.v2_site_manifest.other.push(setting);
                                                    }
                                                    "custom_font" => {
                                                        let location = format!("{} (Line {})", v1_catalog_manifest_path.display(), element.line_number());
                                                        let message = indoc!("
                                                            [IMPORTANT] custom_font has been deprecated over a year ago and has now been removed in favor of more flexible, manual font integration

                                                            Please use the site.assets and site.metadata settings to integrate your custom font(s) now.

                                                            Documentation:
                                                            - site.assets – https://faircamp.org/docs/2.0.0/reference/site/index.html#site.assets
                                                            - site.metadata – https://faircamp.org/docs/2.0.0/reference/site/index.html#site.metadata
                                                        ");

                                                        self.event_with_location(location, message);
                                                    }
                                                    "round_corners" => {
                                                        if value == "disabled" || value == "enabled" {
                                                            let setting = format!("*.theme.round_corners: {value}");
                                                            self.v2_site_manifest.other.push(setting);
                                                        }
                                                    }
                                                    // Technically we deprecated the system_font option¹, but we still kept
                                                    // it in the documentation for some reason. We're keeping it for now.
                                                    //
                                                    // ¹ "Deprecated ~April 2025, eventually remove in the future
                                                    // The functionality for using 'system_font' to specify arbitrary
                                                    // system fonts has been superseded by more flexible and generic
                                                    // functionality provided through the 'site_assets'
                                                    // and 'site_metadata' options. For the time being 'system_font'
                                                    // will still work the way you're using it, but it won't forever -
                                                    // make sure to update at some point."
                                                    "system_font" => {
                                                        if value == "mono" {
                                                            let setting = String::from("*.theme.font: system-mono");
                                                            self.v2_site_manifest.other.push(setting);
                                                        } else if value == "sans" {
                                                            let setting = String::from("*.theme.font: system-sans");
                                                            self.v2_site_manifest.other.push(setting);
                                                        }
                                                    }
                                                    "waveforms" => {
                                                        if value == "absolute" || value == "disabled" || value == "relative" {
                                                            let setting = format!("*.theme.waveforms: {value}");
                                                            self.v2_site_manifest.other.push(setting);
                                                        }
                                                    }
                                                    _ => ()
                                                }
                                            }
                                        }
                                    }

                                    let setting = format!("*.theme.mode: {theme_mode}");
                                    self.v2_site_manifest.other.push(setting);

                                    if !theme_paint.is_empty() {
                                        let attributes = theme_paint
                                            .iter()
                                            .map(|(key, value)| format!("{key} = {value}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("*.theme.{theme_mode}:\n{attributes}");

                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "title" => {
                                    v2_catalog_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                    self.v2_site_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "track_download_access" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "code" => {
                                                let setting = String::from("track.download_access: code");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("track.download_access: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "free" => {
                                                let setting = String::from("track.download_access: free");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "paycurtain" => {
                                                let setting = String::from("track.download_access: paycurtain");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            other if other.starts_with("http://") || other.starts_with("https://") => {
                                                let download_access_setting = String::from("track.download_access: external");
                                                self.v2_site_manifest.other.push(download_access_setting);

                                                let download_links_setting = format!("track.download_links:\n- {other}");
                                                self.v2_site_manifest.other.push(download_links_setting);
                                            }
                                            _ => ()
                                        }
                                    }
                                }
                                "track_downloads" => {
                                    let mut formats = Vec::new();

                                    let mut add_format = |value| {
                                        match value {
                                            "aac" => formats.push("aac"),
                                            "aiff" => formats.push("aiff"),
                                            "alac" => formats.push("alac"),
                                            "flac" => formats.push("flac"),
                                            "mp3" => formats.push("mp3"),
                                            "ogg_vorbis" => formats.push("ogg_vorbis"),
                                            "opus_48" => formats.push("opus_48"),
                                            "opus_96" => formats.push("opus_96"),
                                            "opus" | "opus_128" => formats.push("opus_128"),
                                            "wav" => formats.push("wav"),
                                            _ => ()
                                        }
                                    };

                                    if let Some(value) = element.value() {
                                        add_format(value);
                                    } else if let Some(values) = element.item_values() {
                                        for value in values {
                                            add_format(value);
                                        }
                                    }

                                    if !formats.is_empty() {
                                        let formats = formats
                                            .iter()
                                            .map(|format| format!("- {format}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("track.download_formats:\n{formats}");

                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "track_extras" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "disabled" => {
                                                let setting = String::from("track.extra_downloads: disabled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            "enabled" => {
                                                let setting = String::from("track.extra_downloads: bundled");
                                                self.v2_site_manifest.other.push(setting);
                                            }
                                            _ => ()
                                        }
                                    }
                                }
                                "track_numbering" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("track.numbering: {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "track_price" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("track.price: {value}");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                "unlock_info" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("-- *.unlock_info\n{value}\n-- *.unlock_info");
                                        self.v2_site_manifest.other.push(setting);
                                    }
                                }
                                _ => ()
                            }
                        }
                    }
                }
            }
            Err(err) => {
                let line_number = &err.line;
                let message = &err.message;

                let v1_catalog_manifest_path_display = v1_catalog_manifest_path.display();

                let message = format!("[ERROR] Skipped {v1_catalog_manifest_path_display} due to syntax error in line {line_number}: {message}");

                self.event(message);
            }
        }

        if !opengraph_setting_encountered {
            let message = indoc!("
                [HEADS UP] Link previews (using opengraph metadata) were previously opt-in, but are now enabled by default.

                You have not explicitly configured opengraph, so link previews are now enabled.

                Documentation links for the new, related platform_integration setting in 2.0:
                - artist.platform_integration https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.platform_integration
                - catalog.platform_integration https://faircamp.org/docs/2.0.0/reference/catalog/index.html#catalog.platform_integration
                - multitrack.platform_integration https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.platform_integration
                - track.platform_integration https://faircamp.org/docs/2.0.0/reference/track/index.html#track.platform_integration
                - *.platform_integration https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.platform_integration
            ");

            self.event(message);
        }

        if !v2_catalog_manifest.is_empty() {
            let location = v1_catalog_manifest_path.display().to_string();
            let message = indoc!(r#"
                [HEADS UP] Your 1.x catalog manifest has been automatically split and converted into a catalog and site manifest

                a) A site(.eno) manifest at the root of the site directory (containing site-wide settings)
                b) A catalog(.eno) manifest in its own subdirectory (representing the homepage of your site)

                In 2.0 you can also make artist, multitrack and track pages the homepage – this
                might be preferable if (e.g.) you only present a single artist/band or a single release on it.
                Note that this is not done automatically by the migration because it's rather complicated
                to make that decision correctly on an automated basis – and you as the site owner know best.
                In short: Feel free to merge your 'homepage catalog' data/settings into another page and make
                that the homepage instead!

                Documentation links:
                - Catalog settings: https://faircamp.org/docs/2.0.0/reference/catalog/index.html
                - Site settings: https://faircamp.org/docs/2.0.0/reference/site/index.html
                - Homepage setting:
                 * artist.homepage https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.homepage
                 * catalog.homepage https://faircamp.org/docs/2.0.0/reference/catalog/index.html#catalog.homepage
                 * multitrack.homepage https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.homepage
                 * track.homepage https://faircamp.org/docs/2.0.0/reference/track/index.html#track.homepage
            "#);

            self.event_with_location(location, message);

            // On artist sites it is quite likely that the (generated or
            // user-defined) permalink for the main artist will collide with
            // the generated permalink of the (added by us) v2 catalog
            // (home)page. For this reason we assign a permalink to the v2
            // catalog, and point out to the user that the catalog can be
            // merged into another page if desired.
            let setting = String::from("permalink: homepage");
            v2_catalog_manifest.other.push(setting);

            self.v2_manifests.push(v2_catalog_manifest);
        }

        Ok(())
    }
}
