// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::Path;

use enolib::DocumentNode;
use indoc::{formatdoc, indoc};

use faircamp_util::ffs;

use super::{Migration, V2Manifest};
use super::assign_dir_name;

impl Migration {
    /// Migrate a release.eno manifest located anywhere in a v1 catalog directory
    pub(super) fn read_v1_release_manifest(
        &mut self,
        // When we encounter shortcut artist declarations we need to move
        // those to their own artist manifest and directory, assigning a
        // unique directory name. parent_used_file_names is the list of taken file
        // names in the parent directory of the release directory,
        // against which we need to resolve our new artist directory names.
        parent_used_file_names: &mut HashSet<String>,
        v1_release_manifest_path: &Path,
        v2_defaults_path: Option<&Path>,
        v2_multitrack_dir_path: &Path
    ) -> Result<(), ffs::Error> {
        let content = ffs::read_to_string(&v1_release_manifest_path)?;

        let mut v2_defaults_manifest = v2_defaults_path
            .map(|v2_defaults_path| V2Manifest::new("defaults.eno", v2_defaults_path));
        let mut v2_multitrack_manifest = V2Manifest::new("multitrack.eno", v2_multitrack_dir_path);

        match enolib::parse(&content) {
            Ok(document) => {
                for document_node in document.nodes() {
                    match document_node {
                        DocumentNode::Comment(comment) => {
                            v2_multitrack_manifest.other.push(comment.snippet_with_options(&enolib::TextPrinter, false));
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

                                    let proposed_dir_name = name
                                        .or(permalink)
                                        .unwrap_or("Artist");

                                    let assigned_dir_name = assign_dir_name(
                                        proposed_dir_name,
                                        parent_used_file_names
                                    );

                                    let artist_dir_site_path = v2_multitrack_dir_path
                                        .parent()
                                        .unwrap()
                                        .join(assigned_dir_name);

                                    let mut v2_artist_manifest = V2Manifest::new("artist.eno", &artist_dir_site_path);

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

                                    self.v2_manifests.push(v2_artist_manifest);
                                }
                                "copy_link" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("*.copy_link: {value}");

                                        if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                            v2_defaults_manifest.other.push(setting);
                                        } else {
                                            v2_multitrack_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "cover" => {
                                    if let Some(attributes) = element.attributes() {
                                        for attribute in attributes {
                                            if let Some(value) = attribute.value() {
                                                match attribute.key() {
                                                    "file" => {
                                                        if let Some(encoded_value) = self.encode_file_reference(
                                                            v1_release_manifest_path,
                                                            value
                                                        ) {
                                                            let setting = format!("cover: {encoded_value}");
                                                            v2_multitrack_manifest.other.push(setting);
                                                        }
                                                    }
                                                    "description" => {
                                                        let setting = format!("cover_description: {value}");
                                                        v2_multitrack_manifest.other.push(setting);
                                                    }
                                                    _ => ()
                                                }
                                            }
                                        }
                                    }
                                }
                                "date" => {
                                    if let Some(value) = element.value() {
                                        let location = format!("{} (Line {})", v1_release_manifest_path.display(), element.line_number());
                                        let message = indoc!(r#"
                                            [HEADS UP] The "date" setting was replaced by "released" (with additional options "published"/"updated")

                                            The (sort-only, never shown on the site) "date" setting was replaced
                                            with the (sort-relevant, potentially shown on the site) "released",
                                            and somewhat related "published" and "updated" setting.

                                            You might want to make adjustments as your previous "date" values
                                            might now be shown on the site.

                                            - Documentation for "released": https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.released
                                            - Documentation for "published": https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.published
                                            - Documentation for "updated": https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.updated
                                        "#);

                                        self.event_with_location(location, message);

                                        let setting = format!("released: {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "download_code" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("*.download_codes:\n- {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "download_codes" => {
                                    if let Some(values) = element.item_values() {
                                        let download_codes = values
                                            .map(|value| format!("- {value}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("*.download_codes:\n{download_codes}");

                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "embedding" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("*.embedding: {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "link" => {
                                    if let Some(value) = element.value() {
                                        v2_multitrack_manifest.links.push(value.to_string());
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
                                                let location = format!("{} (Line {})", v1_release_manifest_path.display(), element.line_number());
                                                let message = formatdoc!("
                                                    [HEADS UP] Your rel-me link to {target} has been automatically migrated to use the site.metadata setting

                                                    (Links have been simplified to just label/target use.)

                                                    Documentation:
                                                    - multitrack.links https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.links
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

                                                v2_multitrack_manifest.links.push(link);
                                            }
                                        }
                                    }
                                }
                                "m3u" => {
                                    if let Some(value) = element.value() {
                                        if value == "disabled" || value == "enabled" {
                                            if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                                let setting = format!("*.m3u: {value}");
                                                v2_defaults_manifest.other.push(setting);
                                            } else {
                                                let setting = format!("m3u: {value}");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                        }
                                    }
                                }
                                "more" => {
                                    v2_multitrack_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "more_label" => {
                                    v2_multitrack_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "payment_info" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("-- *.payment_info\n{value}\n-- *.payment_info");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "permalink" => {
                                    v2_multitrack_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "release_artist" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("artists:\n- {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "release_artists" => {
                                    if let Some(values) = element.item_values() {
                                        let artists = values
                                            .map(|value| format!("- {value}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("artists:\n{artists}");

                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "release_download_access" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "code" => {
                                                let setting = String::from("multitrack.download_access: code");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("multitrack.download_access: disabled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "free" => {
                                                let setting = String::from("multitrack.download_access: free");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "paycurtain" => {
                                                let setting = String::from("multitrack.download_access: paycurtain");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            other if other.starts_with("http://") || other.starts_with("https://") => {
                                                let download_access_setting = String::from("multitrack.download_access: external");
                                                v2_multitrack_manifest.other.push(download_access_setting);

                                                let download_links_setting = format!("multitrack.download_links:\n- {other}");
                                                v2_multitrack_manifest.other.push(download_links_setting);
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

                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "release_extras" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "bundled" => {
                                                let setting = String::from("multitrack.extra_downloads: bundled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("multitrack.extra_downloads: disabled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "separate" => {
                                                let setting = String::from("multitrack.extra_downloads: separate");
                                                v2_multitrack_manifest.other.push(setting);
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
                                                v2_multitrack_manifest.other.push(setting);
                                            } else {
                                                let setting = String::from("multitrack.extra_downloads: bundled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                        } else if separate {
                                            let setting = String::from("multitrack.extra_downloads: separate");
                                            v2_multitrack_manifest.other.push(setting);
                                        } else {
                                            let setting = String::from("multitrack.extra_downloads: disabled");
                                            v2_multitrack_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "release_price" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("multitrack.price: {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "speed_controls" => {
                                    if let Some(value) = element.value() {
                                        if value == "enabled" || value == "disabled" {
                                            let setting = format!("track.speed_controls: {value}");
                                            v2_multitrack_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "streaming_quality" => {
                                    if let Some(value) = element.value() {
                                        if value == "frugal" || value == "standard" {
                                            let setting = format!("track.streaming_quality: {value}");
                                            v2_multitrack_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "synopsis" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("-- synopsis\n{value}\n-- synopsis");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "tags" => {
                                    if let Some(value) = element.value() {
                                        if value == "copy" {
                                            v2_multitrack_manifest.other.push(String::from("track.tags.mode: copy"));
                                        } else if value == "remove" {
                                            v2_multitrack_manifest.other.push(String::from("track.tags.mode: untag"));
                                        } else if value == "normalize" {
                                            // This is probably not needed in 99% of real life usecases,
                                            // but if someone overrode tags settings in their setup,
                                            // this is the only correct way to handle it
                                            v2_multitrack_manifest.other.push(String::from("track.tags.mode: retag"));
                                            v2_multitrack_manifest.other.push(String::from("track.tags.album: auto"));
                                            v2_multitrack_manifest.other.push(String::from("track.tags.album_artist: auto"));
                                            v2_multitrack_manifest.other.push(String::from("track.tags.artist: auto"));
                                            v2_multitrack_manifest.other.push(String::from("track.tags.image: omit"));
                                            v2_multitrack_manifest.other.push(String::from("track.tags.title: auto"));
                                            v2_multitrack_manifest.other.push(String::from("track.tags.track: auto"));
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

                                        v2_multitrack_manifest.other.push(String::from("track.tags.mode: retag"));
                                        v2_multitrack_manifest.other.push(format!("track.tags.album: {album}"));
                                        v2_multitrack_manifest.other.push(format!("track.tags.album_artist: {album_artist}"));
                                        v2_multitrack_manifest.other.push(format!("track.tags.artist: {artist}"));
                                        v2_multitrack_manifest.other.push(format!("track.tags.image: {image}"));
                                        v2_multitrack_manifest.other.push(format!("track.tags.title: {title}"));
                                        v2_multitrack_manifest.other.push(format!("track.tags.track: {track}"));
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
                                                            v1_release_manifest_path,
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

                                                        if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                                            v2_defaults_manifest.other.push(setting);
                                                        } else {
                                                            v2_multitrack_manifest.other.push(setting);
                                                        }
                                                    }
                                                    "custom_font" => {
                                                        let location = format!("{} (Line {})", v1_release_manifest_path.display(), element.line_number());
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

                                                        if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                                            v2_defaults_manifest.other.push(setting);
                                                        } else {
                                                            v2_multitrack_manifest.other.push(setting);
                                                        }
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

                                                            if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                                                v2_defaults_manifest.other.push(setting);
                                                            } else {
                                                                v2_multitrack_manifest.other.push(setting);
                                                            }
                                                        } else if value == "sans" {
                                                            let setting = String::from("*.theme.font: system-sans");

                                                            if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                                                v2_defaults_manifest.other.push(setting);
                                                            } else {
                                                                v2_multitrack_manifest.other.push(setting);
                                                            }
                                                        }
                                                    }
                                                    "waveforms" => {
                                                        if value == "absolute" || value == "disabled" || value == "relative" {
                                                            let setting = format!("*.theme.waveforms: {value}");

                                                            if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                                                v2_defaults_manifest.other.push(setting);
                                                            } else {
                                                                v2_multitrack_manifest.other.push(setting);
                                                            }
                                                        }
                                                    }
                                                    _ => ()
                                                }
                                            }
                                        }
                                    }

                                    let setting = format!("*.theme.mode: {theme_mode}");

                                    if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                        v2_defaults_manifest.other.push(setting);
                                    } else {
                                        v2_multitrack_manifest.other.push(setting);
                                    }

                                    if !theme_paint.is_empty() {
                                        let attributes = theme_paint
                                            .iter()
                                            .map(|(key, value)| format!("{key} = {value}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("*.theme.{theme_mode}:\n{attributes}");

                                        if let Some(v2_defaults_manifest) = &mut v2_defaults_manifest {
                                            v2_defaults_manifest.other.push(setting);
                                        } else {
                                            v2_multitrack_manifest.other.push(setting);
                                        }
                                    }
                                }
                                "title" => {
                                    v2_multitrack_manifest.other.push(element.snippet_with_options(&enolib::TextPrinter, false));
                                }
                                "track_artist" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("track.artists:\n- {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "track_artists" => {
                                    if let Some(values) = element.item_values() {
                                        let artists = values
                                            .map(|value| format!("- {value}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");

                                        let setting = format!("track.artists:\n{artists}");

                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "track_download_access" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "code" => {
                                                let setting = String::from("track.download_access: code");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "disabled" => {
                                                let setting = String::from("track.download_access: disabled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "free" => {
                                                let setting = String::from("track.download_access: free");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "paycurtain" => {
                                                let setting = String::from("track.download_access: paycurtain");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            other if other.starts_with("http://") || other.starts_with("https://") => {
                                                let download_access_setting = String::from("track.download_access: external");
                                                v2_multitrack_manifest.other.push(download_access_setting);

                                                let download_links_setting = format!("track.download_links:\n- {other}");
                                                v2_multitrack_manifest.other.push(download_links_setting);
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

                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "track_extras" => {
                                    if let Some(value) = element.value() {
                                        match value {
                                            "disabled" => {
                                                let setting = String::from("track.extra_downloads: disabled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            "enabled" => {
                                                let setting = String::from("track.extra_downloads: bundled");
                                                v2_multitrack_manifest.other.push(setting);
                                            }
                                            _ => ()
                                        }
                                    }
                                }
                                "track_numbering" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("track.numbering: {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "track_price" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("track.price: {value}");
                                        v2_multitrack_manifest.other.push(setting);
                                    }
                                }
                                "unlisted" => {
                                    let setting = format!("visibility: unlisted");
                                    v2_multitrack_manifest.other.push(setting);
                                }
                                "unlock_info" => {
                                    if let Some(value) = element.value() {
                                        let setting = format!("-- *.unlock_info\n{value}\n-- *.unlock_info");
                                        v2_multitrack_manifest.other.push(setting);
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

                let v1_release_manifest_path_display = v1_release_manifest_path.display();

                let message = format!("[ERROR] Skipped {v1_release_manifest_path_display} due to syntax error in line {line_number}: {message}");

                self.event(message);
            }
        }

        self.v2_manifests.push(v2_multitrack_manifest);

        if let Some(v2_defaults_manifest) = v2_defaults_manifest {
            if !v2_defaults_manifest.is_empty() {
                self.v2_manifests.push(v2_defaults_manifest);
            }
        }

        Ok(())
    }
}
