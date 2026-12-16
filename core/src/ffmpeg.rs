// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2023 Deborah Pickett
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::{
    AudioFormat,
    AudioFormatFamily,
    ImageEmbed,
    TagMapping
};

pub struct FFmpeg {
    pub bundled: bool,
    pub executable: PathBuf,
    pub version: Option<String>
}

/// FFmpeg does not always copy tags, this depends on the combination of
/// source and target format for a specific processing run. This function applies
/// extra flags to ensure tag copying in as many format combinations as
/// possible (it might not always be possible).
fn apply_tag_copy_flags(
    command: &mut Command,
    source_format_family: AudioFormatFamily,
    target_format_family: AudioFormatFamily
) {
    // With certain source/target format combinations we need to
    // explicitly map metadata from source to target. We can not
    // apply this explicit mapping by default, because for other
    // format combinations it has the opposite effect - no tags
    // would be copied at all there.

    // If we copy from Ogg Vorbis to anything but Ogg Vorbis or
    // Opus, expliclity map metadata.
    if source_format_family == AudioFormatFamily::OggVorbis {
        match target_format_family {
            AudioFormatFamily::Aac |
            AudioFormatFamily::Aiff |
            AudioFormatFamily::Alac |
            AudioFormatFamily::Flac |
            AudioFormatFamily::Mp3 |
            AudioFormatFamily::Wav => {
                command.arg("-map_metadata").arg("0:s:a:0");
            }
            AudioFormatFamily::OggVorbis |
            AudioFormatFamily::Opus => ()
        }
    }

    // If we copy from Opus to anything but Ogg Vorbis or
    // Opus, expliclity map metadata.
    if source_format_family == AudioFormatFamily::Opus {
        match target_format_family {
            AudioFormatFamily::Aac |
            AudioFormatFamily::Aiff |
            AudioFormatFamily::Alac |
            AudioFormatFamily::Flac |
            AudioFormatFamily::Mp3 |
            AudioFormatFamily::Wav => {
                command.arg("-map_metadata").arg("0:s:a:0");
            }
            AudioFormatFamily::OggVorbis |
            AudioFormatFamily::Opus => ()
        }
    }
}

/// FFmpeg does not always write tags, this depends on the muxer used for
// a specific format. This function applies extra flags to enable tag
// writing for all formats.
fn apply_tag_write_flags(
    command: &mut Command,
    target_format_family: AudioFormatFamily
) {
    // FFmpeg's aiff muxer does not write (ID3v2) tags by default,
    // hence we manually enable it whenever we encode an AIFF file.
    // With this enabled, ID3v2.4 tags are the default to be written.
    // (see https://ffmpeg.org/ffmpeg-formats.html#aiff-1)
    if target_format_family == AudioFormatFamily::Aiff {
        command.arg("-write_id3v2").arg("1");
    }
}

/// Tries to call ffmpeg (with -version) either as an executable in the given
/// directory, or otherwise at the system level. If it succeeds, we assume
/// ffmpeg is available and working and additionally try to parse the version
/// from the output. Parsing the version might fail but is not considered an
/// indicator of ffmpeg being incorrectly configured (there is no stability
/// guarantee for the output of -version). We either return the ffmpeg
/// executable and version as Some(FFmpeg) or None if the probe failed.
fn probe_ffmpeg(executable_dir: Option<&Path>) -> Option<FFmpeg> {
    let executable = match &executable_dir {
        Some(executable_dir) => executable_dir.join("ffmpeg"),
        None => PathBuf::from("ffmpeg")
    };

    let mut ffmpeg_version = Command::new(&executable);

    ffmpeg_version.arg("-version");

    if let Ok(output) = ffmpeg_version.output() && output.status.success() {
        let output = String::from_utf8_lossy(&output.stdout);

        let version = if let Some(remainder) = output.strip_prefix("ffmpeg version ") {
            let version_token = remainder.split_ascii_whitespace().next().unwrap();
            Some(version_token.to_string())
        } else {
            None
        };

        let bundled = executable_dir.is_some();

        let ffmpeg = FFmpeg {
            bundled,
            executable,
            version
        };

        Some(ffmpeg)
    } else {
        None
    }
}

pub fn process(
    cover_path: Option<&PathBuf>,
    ffmpeg: &FFmpeg,
    input_file: &Path,
    output_file: &Path,
    source_format_family: AudioFormatFamily,
    tag_mapping: &TagMapping,
    target_format: AudioFormat
) -> Result<(), String> {
    let mut command = Command::new(&ffmpeg.executable);

    command.arg("-y");
    // The input is from the catalog and untrusted: only plain files, never a URL it names.
    command.arg("-protocol_whitelist").arg("file,pipe");
    command.arg("-i").arg(input_file);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use winapi::um::winbase::CREATE_NO_WINDOW;

        // Prevent a Windows command prompt window from opening for the external
        // command using the CREATE_NO_WINDOW process creation flag.
        // (see https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags#flags)
        command.creation_flags(CREATE_NO_WINDOW);
    }

    match tag_mapping {
        TagMapping::Copy => {
            let target_format_family = target_format.family(source_format_family);

            apply_tag_copy_flags(&mut command, source_format_family, target_format_family);
            apply_tag_write_flags(&mut command, target_format_family);
        }
        TagMapping::Retag {
            album,
            album_artist,
            artist,
            image,
            title,
            track
        } => {
            let target_format_family = target_format.family(source_format_family);

            if let Some(ImageEmbed::Write(_))  = image {
                command.arg("-i").arg(cover_path.unwrap());
            }

            command.arg("-map_metadata").arg("-1");

            if let Some(album) = album {
                command.arg("-metadata").arg(format!("album={}", album));
            }

            if let Some(album_artist) = album_artist {
                command.arg("-metadata").arg(format!("album_artist={}", album_artist));
            }

            if let Some(artist) = artist {
                command.arg("-metadata").arg(format!("artist={}", artist));
            }

            match image {
                Some(ImageEmbed::Copy) => {
                    command.arg("-c:v").arg("copy");
                    command.arg("-disposition:v:0").arg("attached_pic");
                }
                Some(ImageEmbed::Write(_)) => {
                    match target_format_family {
                        AudioFormatFamily::Aac => {
                            // The MP4 muxer stores it as an attached picture.
                            command.arg("-map").arg("0:a");
                            command.arg("-map").arg("1");
                            command.arg("-c:v").arg("copy");
                            command.arg("-disposition:v").arg("attached_pic");
                        }
                        AudioFormatFamily::Aiff => {
                            // Found no working example for adding cover art to AIFF with ffmpeg so far.
                            command.arg("-vn");
                        }
                        AudioFormatFamily::Alac => {
                            // Found no working example for adding cover art to ALAC with ffmpeg so far.
                            command.arg("-vn");
                        }
                        AudioFormatFamily::Flac => {
                            command.arg("-map").arg("0:a");
                            command.arg("-map").arg("1");
                            // TODO: Can/should we put the image description in here or is this a "special" string to help players/converters classify the payload?
                            command.arg("-metadata:s:v").arg("title=\"Album cover\"");
                            command.arg("-metadata:s:v").arg("comment=\"Cover (Front)\"");
                            command.arg("-disposition:v").arg("attached_pic");
                        }
                        AudioFormatFamily::Mp3 => {
                            // See https://ffmpeg.org//ffmpeg-formats.html#mp3
                            command.arg("-map").arg("0:a");
                            command.arg("-map").arg("1");
                            // TODO: Can/should we put the image description in here or is this a "special" string to help players/converters classify the payload?
                            command.arg("-metadata:s:v").arg("title=\"Album cover\"");
                            command.arg("-metadata:s:v").arg("comment=\"Cover (Front)\"");

                            // Downgrade from the default ID3v2.4 tags to ID3v2.3 tags to achieve broader
                            // compatibility with players and operating systems (like for instance Windows).
                            command.arg("-id3v2_version").arg("3");
                        }
                        AudioFormatFamily::OggVorbis => {
                            // This does not seem (trivially) possible.
                            // (see https://superuser.com/questions/1708793/add-art-cover-in-ogg-audio-file)
                            command.arg("-vn");
                        }
                        AudioFormatFamily::Opus => {
                            // ffmpeg does not yet support muxing album cover art in Opus
                            // (see https://stackoverflow.com/questions/67614467/ffmpeg-preserve-album-cover-when-converting-from-mp3-to-opus-ogg)
                            // (see https://trac.ffmpeg.org/ticket/4448)
                            command.arg("-vn");
                        }
                        AudioFormatFamily::Wav => {
                            // Found no working example for adding cover art to WAV with ffmpeg so far.
                            command.arg("-vn");
                        }
                    }
                }
                None => {
                    command.arg("-vn");
                }
            }

            if let Some(title) = title {
                command.arg("-metadata").arg(format!("title={}", title));
            }

            if let Some(track) = track {
                command.arg("-metadata").arg(format!("track={track}"));
            }

            apply_tag_write_flags(&mut command, target_format_family);
        }
        TagMapping::Untag => {
            command.arg("-map_metadata").arg("-1");
            command.arg("-vn");
        }
    }

    // Apply custom codec options based on the target format
    match target_format {
        AudioFormat::Aac => {
            command.arg("-codec:a").arg("aac");
            command.arg("-b:a").arg("256k");
            // The index (moov) goes first so a browser can seek in a long file without fetching
            // all of it.
            command.arg("-movflags").arg("+faststart");
        }
        AudioFormat::Aiff => (),
        AudioFormat::Alac => {
            command.arg("-vn");
            command.arg("-codec:a").arg("alac");
        }
        AudioFormat::Flac => (),
        AudioFormat::Mp3VbrV0 => {
            command.arg("-codec:a").arg("libmp3lame");
            command.arg("-qscale:a").arg("0");
        }
        AudioFormat::Mp3VbrV5 => {
            command.arg("-codec:a").arg("libmp3lame");
            command.arg("-qscale:a").arg("5");
        }
        AudioFormat::Mp3VbrV7 => {
            command.arg("-codec:a").arg("libmp3lame");
            command.arg("-qscale:a").arg("7");
        }
        AudioFormat::OggVorbis => (),
        AudioFormat::Opus48Kbps => {
            command.arg("-codec:a").arg("libopus");
            command.arg("-b:a").arg("48k");
        }
        AudioFormat::Opus96Kbps => {
            command.arg("-codec:a").arg("libopus");
            command.arg("-b:a").arg("96k");
        }
        AudioFormat::Opus128Kbps => {
            command.arg("-codec:a").arg("libopus");
            command.arg("-b:a").arg("128k");
        }
        AudioFormat::Original => {
            command.arg("-codec:a").arg("copy");
        }
        AudioFormat::Wav => ()
    }

    command.arg(output_file);

    match command.output() {
        Ok(output) => {
            if output.status.success() {
                Ok(())
            } else {
                let ffmpeg_output = process_debug_output(output);
                Err(format!("The ffmpeg child process returned an error exit code.\n\n{}", ffmpeg_output))
            }
        }
        Err(err) => Err(format!("The ffmpeg child process could not be executed.\n\n{err}"))
    }
}

fn process_debug_output(output: Output) -> String {
    let stderr = String::from_utf8(output.stderr).unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();

    format!("stderr: {}\n\nstdout: {}", stderr, stdout)
}

impl FFmpeg {
    /// ffprobe ships beside ffmpeg, bundled or in PATH alike.
    pub fn ffprobe_executable(&self) -> PathBuf {
        self.executable.with_file_name("ffprobe")
    }

    pub fn locate() -> Option<FFmpeg> {
        // Probe ffmpeg as a binary adjacent to the faircamp binary itself. We use
        // this primarily for platforms that require bundled versions of ffmpeg to be
        // shipped with Faircamp.
        #[cfg(any(feature = "force-bundled-ffmpeg", feature = "use-bundled-ffmpeg"))]
        {
            use std::env;

            let current_exe = env::current_exe().unwrap();
            let executable_dir = current_exe.parent().unwrap();

            let bundled_ffmpeg = probe_ffmpeg(Some(executable_dir));

            if bundled_ffmpeg.is_some() {
                return bundled_ffmpeg;
            }
        }

        // Probe ffmpeg at the system level (it needs to be in PATH)
        #[cfg(not(feature = "force-bundled-ffmpeg"))]
        {
            let system_ffmpeg = probe_ffmpeg(None);

            if system_ffmpeg.is_some() {
                return system_ffmpeg;
            }
        }

        None
    }
}
