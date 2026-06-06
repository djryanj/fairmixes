// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::fs::File;
use std::io::prelude::*;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use rayon::prelude::*;
use sanitize_filename::sanitize;
use zip::{CompressionMethod, ZipWriter};
use zip::write::SimpleFileOptions;

use faircamp_util::{
    deduplicate_filename,
    url_safe_hash_base64
};

use crate::{
    Archive,
    Asc,
    Asset,
    AssetIntent,
    Cache,
    Context,
    DownloadAccessBundle,
    Locale,
    Multitrack,
    MutateStale,
    PreprocessingError,
    Processing,
    ProcessingMessageCategory,
    ProcArchive,
    ProcCover,
    ProcExtra,
    ProcFeedImage,
    ProcMultitrack,
    ProcPodcastMeta,
    ProcTrackOrder,
    Reporter,
    Site,
    TagMapping,
    Track
};
use crate::markdown;
use crate::util::uid;

use super::ASSET_BASENAME_ON_FILESYSTEM_MAX_CHARS;
use super::{
    compute_track_asset_basename,
    preprocess_theme,
    preprocess_track
};

/// For assets written into archives we use a more relaxed max character
/// limit, as we control the length of the path prefix inside the archive.
const ASSET_BASENAME_IN_ARCHIVE_MAX_CHARS: usize = 128;

/// Use the gathered manifest data and tag metadata for the multitrack to compute
/// the basename for multitrack archives we are writing in our build directory.
pub fn compute_multitrack_asset_basename(
    main_artists: &[String],
    max_chars: usize,
    title: &str
) -> String {
    let sanitized_title = sanitize(title);

    if sanitized_title.chars().count() > max_chars {
        let truncated_sanitized_title = String::from_iter(
            sanitized_title
                .chars()
                .take(max_chars - 3)
                .collect::<Vec<char>>()
        );

        return format!("{truncated_sanitized_title}...");
    }

    if main_artists.is_empty() {
        return sanitized_title;
    }

    let sanitized_main_artists = main_artists
        .iter()
        .map(|artist| sanitize(&artist))
        .collect::<Vec<String>>()
        .join(", ");

    let sanitized_main_artists_and_title = format!("{sanitized_main_artists} - {sanitized_title}");

    if sanitized_main_artists_and_title.chars().count() > max_chars {
        sanitized_title
    } else {
        sanitized_main_artists_and_title
    }
}

/// If candidate_filename is not among used_filenames, simply returns candidate_filename.
/// Otherwise makes modifications to candidate_filename until it does not anymore collide
/// with an already used filename.
fn deduplicate_extra_filename(
    candidate_filename: &str,
    used_filenames: &HashSet<String>
) -> String {
    let mut filename = candidate_filename.to_string();

    while used_filenames.contains(&filename) {
        filename = deduplicate_filename(&filename);
    }

    filename
}

/// Writes multitrack downloads (zip archives including track audio files,
/// covers and extras, as well as multitrack cover and extras) to the cache
/// directory.
pub fn preprocess_downloadable_files<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &Mutex<Cache>,
    context: &Context,
    locale: &Locale,
    multitrack: &Multitrack,
    processing: &Processing<R>,
    site: &Site
) -> Result<Vec<ProcArchive>, PreprocessingError> {
    if
        multitrack.download_access().disabled_or_external() ||
        // TODO: Here we exclude tracks without audio_view, but we don't do
        // this when we compute the archive hash – consider which of the two
        // is correct and then use the same logic in both spots.
        multitrack.public_tracks_unsorted().iter().all(|track| track.audio_view.is_none())
    {
        return Ok(Vec::new());
    }

    let mut proc_archives = Vec::new();

    let archives = multitrack.get_or_create_archives(
        cache,
        locale,
        site
    );

    // Write multitrack archives (includes transcoding of tracks where required)
    for download_format in multitrack.download_formats() {
        let audio_format = download_format.as_audio_format();

        // First, attempt to directly use an existing archive from the cache.

        {
            let mut formats = archives.formats.lock().unwrap();

            if let Some(format) = formats
                .iter_mut()
                .find(|archive| archive.format == audio_format)
            {
                format.asset.unmark_stale();

                let proc_archive = ProcArchive::from(
                    &format.asset,
                    audio_format,
                    context,
                    multitrack
                );

                archives
                    .to_snapshot(formats.clone())
                    .persist(&context.cache_dir)?;

                proc_archives.push(proc_archive);

                continue;
            }
        }

        // Second, compute and write zip archive for required format (to cache)
        // if not yet available

        processing.cancellation_checkpoint::<PreprocessingError>()?;

        let cached_archive_filename = format!("{}.zip", uid());

        let title = multitrack.title();
        let message = format!("Creating download archive for multitrack '{title}' ({audio_format})");
        processing.report(ProcessingMessageCategory::ArchiveProcessing, message);

        let zip_file = File::create(context.cache_dir.join(&cached_archive_filename)).unwrap();
        let mut zip_writer = ZipWriter::new(zip_file);
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o755);

        let mut buffer = Vec::new();

        let mut used_filenames_multitrack_level = HashSet::new();

        let mut public_tracks_in_stable_order = multitrack.public_tracks_unsorted();

        // The order in which we process tracks is mostly irrelevant, given
        // that ordering inside a zip archive is considered a
        // representational choice from a user perspective. However, as we
        // are potentially resolving file naming conflicts when we add extra
        // files for each track, and because we also care about deterministic
        // stability, we sort them anway. Our sort criteria – track number
        // and title – are the most obvious criteria and both contained in
        // the subset of properties that are factored into the hash
        // signature for the archive.
        public_tracks_in_stable_order.sort_by(|a, b| {
            Track::cmp_number_then_title(a, b, Asc)
        });

        for track in public_tracks_in_stable_order {
            let track_basename = compute_track_asset_basename(
                ASSET_BASENAME_IN_ARCHIVE_MAX_CHARS,
                site,
                track,
            );

            if let Some(audio_view) = &track.audio_view {
                let tag_mapping = TagMapping::for_multitrack_track(
                    audio_view,
                    multitrack,
                    site,
                    track
                );

                let cover_path = track.manifest.settings.cover
                    .value()
                    .or(multitrack.manifest.settings.multitrack.cover.value())
                    .map(|described_image|
                        context.site_dir.join(&described_image.file_meta.path)
                    );

                // Process track towards target download format and
                // tag mapping (to cache) if not yet available
                let (source_path, _size) = audio_view.procure_asset(
                    AssetIntent::Intermediate,
                    audio_format,
                    build_invocation_time,
                    context,
                    cover_path.as_ref(),
                    processing,
                    &tag_mapping
                )?;

                let target_extension = audio_format.extension(audio_view).to_string();

                let target_filename = format!("{track_basename}.{target_extension}");

                zip_writer.start_file(&*target_filename, options).unwrap();
                used_filenames_multitrack_level.insert(target_filename);

                let mut zip_inner_file = File::open(source_path).unwrap();

                zip_inner_file.read_to_end(&mut buffer).unwrap();
                zip_writer.write_all(&buffer).unwrap();
                buffer.clear();
            }

            // Write track cover and/or extras to a subdirectory named like the track
            if track.manifest.settings.cover.is_set() ||
                (
                    multitrack.extra_downloads().bundled() &&
                    track.extra_downloads().bundled() &&
                    !track.extras.is_empty()
                )
            {
                let mut used_filenames_track_level = HashSet::new();

                let extras_label = track.extras_label()
                    .map(|string| string.as_str())
                    .unwrap_or(*locale.translations.extras);

                let extra_dirname = format!("{track_basename} ({extras_label})");

                zip_writer.add_directory(&extra_dirname, options).unwrap();

                // Write track cover
                if let Some(described_image) = track.manifest.settings.cover.value() {
                    processing.cancellation_checkpoint::<PreprocessingError>()?;

                    let source_path = &described_image.file_meta.path;

                    let mut image_mutable = described_image.mutable.lock().unwrap();

                    // Technically we should only request/compute a
                    // single asset specifically suitable for
                    // inclusion in the download here, not all of
                    // them as we use them for display on the
                    // website. That should go hand in hand with
                    // marking this single asset with
                    // AssetIntent::Intermediate, i.e. immediately
                    // beginning its decay in the cache for future
                    // removal.
                    let cover_assets = image_mutable.cover_assets(
                        context,
                        processing,
                        source_path
                    )?;

                    let cover_filename = String::from("cover.jpg");
                    let cover_path = format!("{extra_dirname}/{cover_filename}");

                    zip_writer.start_file(cover_path, options).unwrap();
                    used_filenames_track_level.insert(cover_filename);

                    let mut zip_inner_file = File::open(
                        context.cache_dir.join(&cover_assets.largest().filename)
                    ).unwrap();

                    zip_inner_file.read_to_end(&mut buffer).unwrap();
                    zip_writer.write_all(&buffer).unwrap();
                    buffer.clear();

                    described_image
                        .to_snapshot(image_mutable.clone())
                        .persist(&context.cache_dir)?;
                }

                // Write track extras
                if multitrack.extra_downloads().bundled() && track.extra_downloads().bundled() {
                    for extra in &track.extras {
                        processing.cancellation_checkpoint::<PreprocessingError>()?;

                        let extra_filename = deduplicate_extra_filename(
                            &extra.sanitized_filename,
                            &used_filenames_track_level
                        );

                        let extra_path = format!("{extra_dirname}/{extra_filename}");

                        zip_writer.start_file(extra_path, options).unwrap();
                        used_filenames_track_level.insert(extra_filename);

                        let mut zip_inner_file = File::open(
                            context.site_dir.join(&extra.file_meta.path)
                        ).unwrap();

                        zip_inner_file.read_to_end(&mut buffer).unwrap();
                        zip_writer.write_all(&buffer).unwrap();
                        buffer.clear();
                    }
                }
            }
        }

        // Write multitrack cover
        if let Some(described_image) = multitrack.manifest.settings.multitrack.cover.value() {
            processing.cancellation_checkpoint::<PreprocessingError>()?;

            let source_path = &described_image.file_meta.path;

            let mut image_mutable = described_image.mutable.lock().unwrap();

            // Technically we should only request/compute a
            // single asset specifically suitable for
            // inclusion in the download here, not all of
            // them as we use them for display on the
            // website. That should go hand in hand with
            // marking this single asset with
            // AssetIntent::Intermediate, i.e. immediately
            // beginning its decay in the cache for future
            // removal.
            let cover_assets = image_mutable.cover_assets(
                context,
                processing,
                source_path
            )?;

            let cover_filename = String::from("cover.jpg");

            zip_writer.start_file(&*cover_filename, options).unwrap();
            used_filenames_multitrack_level.insert(cover_filename);

            let mut zip_inner_file = File::open(
                context.cache_dir.join(&cover_assets.largest().filename)
            ).unwrap();

            zip_inner_file.read_to_end(&mut buffer).unwrap();
            zip_writer.write_all(&buffer).unwrap();
            buffer.clear();

            described_image
                .to_snapshot(image_mutable.clone())
                .persist(&context.cache_dir)?;
        }

        // Write multitrack extras
        if multitrack.extra_downloads().bundled() {
            for extra in &multitrack.extras {
                processing.cancellation_checkpoint::<PreprocessingError>()?;

                let extra_filename = deduplicate_extra_filename(
                    &extra.sanitized_filename,
                    &used_filenames_multitrack_level
                );

                zip_writer.start_file(&*extra_filename, options).unwrap();
                used_filenames_multitrack_level.insert(extra_filename);

                let mut zip_inner_file = File::open(
                    context.site_dir.join(&extra.file_meta.path)
                ).unwrap();

                zip_inner_file.read_to_end(&mut buffer).unwrap();
                zip_writer.write_all(&buffer).unwrap();
                buffer.clear();
            }
        }

        processing.cancellation_checkpoint::<PreprocessingError>()?;

        match zip_writer.finish() {
            Ok(_) => {
                let asset = Asset::new(
                    AssetIntent::Deliverable,
                    build_invocation_time,
                    context,
                    cached_archive_filename
                );

                let proc_archive = ProcArchive::from(
                    &asset,
                    audio_format,
                    context,
                    multitrack
                );

                proc_archives.push(proc_archive);

                let archive = Archive::new(asset, audio_format);

                let formats_snapshot = {
                    let mut formats = archives.formats.lock().unwrap();
                    formats.push(archive);
                    formats.clone()
                };

                archives
                    .to_snapshot(formats_snapshot)
                    .persist(&context.cache_dir)?;
            }
            Err(err) => panic!("{}", err)
        }
    }

    Ok(proc_archives)
}

pub fn preprocess_multitrack<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &Mutex<Cache>,
    context: &Context,
    locale: &Locale,
    multitrack: &Multitrack,
    processing: &Processing<R>,
    site: &Site
) -> Result<ProcMultitrack, PreprocessingError> {
    // Preprocess multitrack theme
    let multitrack_theme = preprocess_theme(
        build_invocation_time,
        context,
        processing,
        multitrack.theme()
    )?;

    let mut feed_image = None;
    let multitrack_cover;

    // We already need to resolve the final track ordering, so we can use it
    // for various preprocessing steps that depend on this information
    let order = ProcTrackOrder::new(multitrack);

    // Write multitrack cover image
    if let Some(image_view) = multitrack.cover() {
        let content_hash = image_view.hash.as_url_safe_base64();
        let source_path = &image_view.file_meta.path;

        let mut image_mutable = image_view.mutable.lock().unwrap();

        let cover_assets = image_mutable.cover_assets(
            context,
            processing,
            source_path
        )?;

        multitrack_cover = Some(ProcCover::from(
            content_hash.clone(),
            context,
            cover_assets,
            multitrack.cover_description().cloned()
        ));

        // Write cover image as feed image
        if site.base_url().is_some() && multitrack.feeds().any_requested() {
            let source_path = &image_view.file_meta.path;

            let feed_image_asset = image_mutable.feed_asset(
                context,
                processing,
                source_path
            )?;

            feed_image = Some(ProcFeedImage::from(
                content_hash,
                context,
                multitrack.cover_description().cloned(),
                feed_image_asset
            ));
        }

        image_view
            .to_snapshot(image_mutable.clone())
            .persist(&context.cache_dir)?;
    } else {
        // Procedural cover generation factors in (and thus depends on) the
        // final presentational order of tracks on the site. However, we only
        // use the configured order criterion (e.g. track number or release
        // date), and discard the sort direction, instead always sorting in
        // ascending order. The reason for this is that the overall
        // appearance of the procedural cover arguably depends on the order
        // of tracks, but the notion of top/bottom/first/last does not exist
        // as such in the generated covers. Therefore it's preferable for us
        // to increase stability and avoid re-processing covers with
        // semantically meaningless differences.
        let public_tracks_in_ascending_track_order = multitrack.public_tracks_sorted(order.asc());

        let procedural_cover = cache.lock().unwrap().get_or_create_procedural_cover(
            context,
            multitrack.theme_cover_generator(),
            processing,
            &multitrack.title(),
            &public_tracks_in_ascending_track_order
        )?;

        let content_hash = url_safe_hash_base64(&procedural_cover.signature);

        let procedural_cover_mutable = procedural_cover.mutable.lock().unwrap();

        multitrack_cover = Some(ProcCover::from_procedural(
            content_hash,
            context,
            &procedural_cover_mutable
        ));

        // TODO: We don't get feed images from procedural covers right
        // now? (could be trivial to re-use cover image(s) 1:1?)
    }

    // Technically we could leave these tracks unsorted as order only becomes
    // relevant when we actually render artifacts (html, rss, m3u, etc.) in
    // the renderer, but for more deterministic results we do it anyway. We
    // use the final resolved track order, but force ascending direction,
    // given this factor does not matter for stabilizing order here.
    let published_tracks_in_ascending_track_order = multitrack.published_tracks_sorted(order.asc());

    // Preprocess non-offline tracks inside the multitrack release
    let tracks = published_tracks_in_ascending_track_order
        .par_iter()
        .map(|track| {
            let tag_mapping_option = if let Some(audio_view) = &track.audio_view {
                let tag_mapping = TagMapping::for_multitrack_track(
                    audio_view,
                    multitrack,
                    site,
                    track
                );

                Some(tag_mapping)
            } else {
                None
            };

            preprocess_track(
                build_invocation_time,
                cache,
                context,
                Some(multitrack),
                processing,
                site,
                &tag_mapping_option,
                track
            )
        })
        .collect::<Result<_, _>>()?;

    let archives = preprocess_downloadable_files(
        build_invocation_time,
        cache,
        context,
        locale,
        multitrack,
        processing,
        site
    )?;

    let extras = multitrack.extras
        .iter()
        .map(|extra| ProcExtra::from(context, extra))
        .collect();

    let download_access = DownloadAccessBundle::assemble(
        multitrack.download_access(),
        multitrack.download_codes(),
        multitrack.download_links(),
        multitrack.payment_info(),
        multitrack.price(),
        multitrack.unlock_info()
    );

    let more = multitrack.more()
        .map(|more| markdown::to_html_and_stripped(site.base_url(), more));

    let (main_artists, support_artists) = multitrack.artists(site);

    let podcast = ProcPodcastMeta {
        categories: multitrack.podcast_categories().to_vec(),
        explicit: multitrack.podcast_explicit()
    };

    let title = multitrack.title();

    let asset_basename = compute_multitrack_asset_basename(
        &main_artists,
        ASSET_BASENAME_ON_FILESYSTEM_MAX_CHARS,
        &title
    );

    let proc_multitrack = ProcMultitrack {
        archives,
        asset_basename,
        copy_link: multitrack.copy_link(),
        cover: multitrack_cover,
        download_access,
        embedding: multitrack.embedding(),
        extra_downloads: multitrack.extra_downloads().clone(),
        extras,
        extras_label: multitrack.extras_label().cloned(),
        feed_image,
        feeds: multitrack.feeds().into(),
        homepage: multitrack.homepage(),
        links: multitrack.links().to_vec(),
        local_page: multitrack.local_page(),
        m3u: multitrack.m3u(),
        main_artists,
        more,
        more_label: multitrack.more_label().cloned(),
        offline: multitrack.offline(),
        order,
        permalink: multitrack.permalink().value,
        platform_integration: multitrack.platform_integration(),
        podcast,
        presentation: multitrack.presentation(),
        published: multitrack.published(),
        released: multitrack.released(),
        searchable: multitrack.searchable(),
        source_path: multitrack.source_path.normalized().to_string(),
        speed_controls: multitrack.speed_controls(),
        support_artists,
        synopsis: multitrack.synopsis().cloned(),
        theme: multitrack_theme,
        title,
        tracks,
        unlisted: multitrack.unlisted(),
        updated: multitrack.updated()
    };

    Ok(proc_multitrack)
}
