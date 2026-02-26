// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::sync::Mutex;

use chrono::{DateTime, Utc};

use faircamp_util::url_safe_hash_base64;

use crate::{
    AssetIntent,
    AudioFormat,
    Cache,
    Catalog,
    Context,
    DownloadAccessBundle,
    Processing,
    ProcAudio,
    ProcAudioAsset,
    ProcAudioFormat,
    ProcCover,
    ProcExtra,
    ProcTrack,
    Release,
    Reporter,
    TagMapping,
    Track,
    TrackNumber
};
use crate::markdown;

use super::ASSET_BASENAME_ON_FILESYSTEM_MAX_CHARS;
use super::{
    compute_track_asset_basename,
    preprocess_theme
};

pub fn preprocess_track<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &Mutex<Cache>,
    catalog: &Catalog,
    context: &Context,
    processing: &Processing<R>,
    release: Option<&Release>,
    tag_mapping_option: &Option<TagMapping>,
    track: &Track,
    track_number: TrackNumber
) -> Result<ProcTrack, io::Error> {
    // Preprocess track theme
    let track_theme = preprocess_theme(
        build_invocation_time,
        context,
        processing,
        track.theme.resolved()
    )?;

    let mut track_cover = None;

    // Write track cover image
    if let Some(described_image) = &track.cover {
        let content_hash = described_image.hash.as_url_safe_base64();
        let source_path = &described_image.file_meta.path;

        let mut image_mutable = described_image.mutable.lock().unwrap();

        let cover_assets = image_mutable.cover_assets(
            context,
            processing,
            source_path
        );

        track_cover = Some(ProcCover::from(
            content_hash,
            context,
            cover_assets,
            described_image.description.clone()
        ));

        described_image
            .to_snapshot(image_mutable.clone())
            .persist(&context.cache_dir)?;
    } if release.is_none() {
        // If this track exists outside a multitrack context we generate a
        // procedural cover for it when there is no user-set cover image for
        // it.

        let procedural_cover = cache.lock().unwrap().get_or_create_procedural_cover(
            context,
            track.theme.cover_generator.resolved(),
            processing,
            &track.title(),
            &[track]
        )?;

        let content_hash = url_safe_hash_base64(&procedural_cover.signature);

        let procedural_cover_mutable = procedural_cover.mutable.lock().unwrap();

        track_cover = Some(ProcCover::from_procedural(
            content_hash,
            context,
            &procedural_cover_mutable
        ));
    }

    let audio = if let Some(audio_view) = &track.audio_view {
        // For tracks in releases, tag_mapping_option has been already
        // constructed from release and track, otherwise we now construct it
        // on the fly from just the track.
        let tag_mapping = match tag_mapping_option {
            Some(tag_mapping) => tag_mapping,
            None => {
                &TagMapping::for_standalone_track(
                    audio_view,
                    catalog,
                    track,
                    track_number
                )
            }
        };

        let mut audio_assets = Vec::new();

        let cover_path = track.cover
            .as_ref()
            .or(release.and_then(|release| release.cover.as_ref()))
            .map(|described_image| {
                context.catalog_dir.join(&described_image.file_meta.path)
            });

        let mut requested_formats = Vec::new();

        pub struct RequestedFormat {
            pub download: bool,
            pub format: AudioFormat,
            pub stream: bool
        }

        // Register requested streaming formats
        for audio_format in track.streaming_quality.resolved().formats() {
            let requested_format = RequestedFormat {
                download: false,
                format: audio_format,
                stream: true
            };

            requested_formats.push(requested_format);
        }

        // Register requested download formats
        if !track.download_access.resolved().disabled_or_external() {
            for download_format in track.download_formats.resolved() {
                let audio_format = download_format.as_audio_format();

                if let Some(requested_format) = requested_formats
                    .iter_mut()
                    .find(|requested_format| requested_format.format == audio_format)
                {
                    requested_format.download = true;
                } else {
                    let requested_format = RequestedFormat {
                        download: true,
                        format: audio_format,
                        stream: false
                    };

                    requested_formats.push(requested_format);
                }
            }
        }

        // Write download and streaming audio files as requested
        for requested_format in requested_formats {
            let audio_format = requested_format.format;
            let download = requested_format.download;
            let stream = requested_format.stream;

            // Process track towards target download format and
            // tag mapping (to cache) if not yet available
            let (path, size) = audio_view.procure_asset(
                AssetIntent::Deliverable,
                audio_format,
                build_invocation_time,
                context,
                cover_path.as_ref(),
                processing,
                tag_mapping
            )?;

            let format = ProcAudioFormat::from(&audio_view, audio_format);
            let key = audio_format.key().to_string();

            let audio_asset = ProcAudioAsset {
                download,
                format,
                key,
                path,
                size,
                stream
            };

            audio_assets.push(audio_asset);
        }

        let audio_mutable = audio_view.mutable.lock().unwrap();
        let audio_meta = audio_mutable.meta.as_ref().unwrap();

        let proc_audio = ProcAudio {
            assets: audio_assets,
            duration: audio_meta.duration_seconds,
            peaks: audio_mutable.peaks.as_ref().unwrap().clone()
        };

        Some(proc_audio)
    } else {
        None
    };

    // TODO: Should this be gated behind track.download_access (?)
    let extras = track.extras
        .iter()
        .map(|extra| ProcExtra::from(context, extra))
        .collect();

    let download_access = DownloadAccessBundle::assemble(
        track.download_access.resolved(),
        track.download_codes.resolved(),
        track.payment_info.resolved(),
        track.price.resolved(),
        track.unlock_info.resolved()
    );

    let artists = track.artists(catalog);

    let more = track.more
        .as_ref()
        .map(|more| markdown::to_html_and_stripped(&catalog.base_url, more));

    let asset_basename = compute_track_asset_basename(
        catalog,
        ASSET_BASENAME_ON_FILESYSTEM_MAX_CHARS,
        track,
        track_number
    );

    let proc_track = ProcTrack {
        artists,
        asset_basename,
        audio,
        copy_link: *track.copy_link.resolved(),
        cover: track_cover,
        download_access,
        embedding: *track.embedding.resolved(),
        extra_downloads: *track.extra_downloads.resolved(),
        extras,
        index_page: track.index_page,
        links: track.links.clone(),
        more,
        more_label: track.more_label.resolved().clone(),
        number: track_number,
        number_formatted: track_number.format(track.track_numbering.resolved()),
        permalink: track.permalink(release).value,
        podcast_explicit: *track.podcast_explicit.resolved(),
        speed_controls: *track.speed_controls.resolved(),
        synopsis: track.synopsis.clone(),
        theme: track_theme,
        title: track.title(),
        unlisted: track.unlisted
    };

    Ok(proc_track)
}
