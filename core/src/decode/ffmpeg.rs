// SPDX-FileCopyrightText: 2026 fairmixes contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reading audio through ffprobe and ffmpeg, for what no decoder compiled in here covers (AAC
//! in an .m4a). The files come from the catalog and are untrusted, so both tools run with every
//! protocol but plain files switched off, no stdin, a deadline, and a cap on what is read back.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::FFmpeg;

use super::{DecodeResult, ZERO_LENGTH_MESSAGE};

const PROBE_TIMEOUT: Duration = Duration::from_secs(60);

// Generous: a whole two-hour mix builds, transcodes included, in under three minutes. This only
// stops a file that makes ffmpeg spin.
const DECODE_TIMEOUT: Duration = Duration::from_secs(30 * 60);

// Peaks need a coarse mono signal and nothing more, and every sample is held in memory: two hours
// of 48 kHz stereo as f32 is 2.7 GB, the same two hours at this rate is 230 MB.
const DECODE_SAMPLE_RATE: u32 = 8000;
const MAX_DECODE_SECONDS: u64 = 12 * 60 * 60;
const MAX_DECODE_BYTES: u64 = MAX_DECODE_SECONDS * DECODE_SAMPLE_RATE as u64 * 4;

const MAX_PROBE_BYTES: u64 = 64 * 1024;
const KEPT_STDERR_BYTES: usize = 4096;

#[derive(Debug, PartialEq)]
pub struct Probe {
    pub channels: u16,
    pub codec: String,
    pub duration: f32,
    pub sample_rate: u32
}

/// Parses ffprobe's `-of default=noprint_wrappers=1` output. The stream and the container may
/// both report a duration, and either may say N/A; the last number wins, which is the container's
/// and is the more reliable one for an .m4a.
pub fn parse_probe(output: &str) -> Result<Probe, String> {
    let mut channels = None;
    let mut codec = None;
    let mut duration = None;
    let mut sample_rate = None;

    for line in output.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };

        match key {
            "channels" => channels = value.parse::<u16>().ok().or(channels),
            "codec_name" => codec = Some(value.to_string()),
            "duration" => duration = value.parse::<f32>().ok().or(duration),
            "sample_rate" => sample_rate = value.parse::<u32>().ok().or(sample_rate),
            _ => ()
        }
    }

    match (channels, codec, duration, sample_rate) {
        (Some(channels), Some(codec), Some(duration), Some(sample_rate)) => {
            if !(duration.is_finite() && duration > 0.0) || channels == 0 || sample_rate == 0 {
                return Err(ZERO_LENGTH_MESSAGE.to_string());
            }

            Ok(Probe { channels, codec, duration, sample_rate })
        }
        _ => Err(String::from("ffprobe did not report an audio stream with a codec, channel count, sample rate and duration"))
    }
}

pub fn probe(ffmpeg: &FFmpeg, path: &Path) -> Result<Probe, String> {
    let mut command = Command::new(ffmpeg.ffprobe_executable());

    command
        .args(["-v", "error", "-protocol_whitelist", "file,pipe"])
        .args(["-select_streams", "a:0"])
        .args(["-show_entries", "stream=codec_name,channels,sample_rate,duration:format=duration"])
        .args(["-of", "default=noprint_wrappers=1"])
        .arg("-i")
        .arg(path);

    let output = run_limited(command, PROBE_TIMEOUT, MAX_PROBE_BYTES)?;

    parse_probe(&String::from_utf8_lossy(&output))
}

fn samples_from_f32le(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

/// Decodes the first audio stream to mono samples at a fixed low rate. The channel count and
/// sample rate reported are the file's own (from ffprobe); only the samples are reduced.
pub fn decode(ffmpeg: &FFmpeg, path: &Path) -> Result<DecodeResult, String> {
    let probe = probe(ffmpeg, path)?;

    let mut command = Command::new(&ffmpeg.executable);

    command
        .arg("-nostdin")
        .args(["-v", "error", "-protocol_whitelist", "file,pipe"])
        .arg("-i")
        .arg(path)
        .args(["-map", "0:a:0", "-vn", "-ac", "1"])
        .arg("-ar")
        .arg(DECODE_SAMPLE_RATE.to_string())
        .args(["-f", "f32le", "pipe:1"]);

    let bytes = run_limited(command, DECODE_TIMEOUT, MAX_DECODE_BYTES)?;
    let samples = samples_from_f32le(&bytes);

    if samples.is_empty() {
        return Err(ZERO_LENGTH_MESSAGE.to_string());
    }

    Ok(DecodeResult {
        channels: probe.channels,
        duration: probe.duration,
        sample_count: samples.len() as u32,
        sample_rate: probe.sample_rate,
        samples
    })
}

/// Reads and discards everything, keeping only the first `keep` bytes: a child that fills a pipe
/// nobody reads blocks forever.
fn drain<R: Read + Send + 'static>(mut source: R, keep: usize) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut chunk = [0u8; 8192];

        loop {
            match source.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    let room = keep.saturating_sub(kept.len());
                    kept.extend_from_slice(&chunk[..count.min(room)]);
                }
            }
        }

        kept
    })
}

/// Runs a command to completion and returns its stdout, or an error carrying what it wrote to
/// stderr. Fails, killing the child, if it outlives `timeout` or writes more than `max_stdout`.
fn run_limited(mut command: Command, timeout: Duration, max_stdout: u64) -> Result<Vec<u8>, String> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use winapi::um::winbase::CREATE_NO_WINDOW;

        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|err| format!("The ffmpeg child process could not be executed.\n\n{err}"))?;

    let stderr = drain(child.stderr.take().unwrap(), KEPT_STDERR_BYTES);
    let stdout = child.stdout.take().unwrap();

    // One byte past the cap is how we notice the cap was exceeded.
    let reader = thread::spawn(move || {
        let mut buffer = Vec::new();
        let result = stdout.take(max_stdout + 1).read_to_end(&mut buffer);
        (buffer, result)
    });

    let started = Instant::now();

    while !reader.is_finished() {
        if started.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("The ffmpeg child process timed out after {} seconds.", timeout.as_secs()));
        }

        thread::sleep(Duration::from_millis(10));
    }

    let (buffer, read_result) = reader.join().unwrap();

    if buffer.len() as u64 > max_stdout {
        let _ = child.kill();
        let _ = child.wait();
        return Err(String::from("The ffmpeg child process produced more output than is allowed."));
    }

    if let Err(err) = read_result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("Reading from the ffmpeg child process failed.\n\n{err}"));
    }

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("The ffmpeg child process timed out after {} seconds.", timeout.as_secs()));
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(err) => return Err(format!("Waiting for the ffmpeg child process failed.\n\n{err}"))
        }
    };

    if status.success() {
        Ok(buffer)
    } else {
        let stderr = String::from_utf8_lossy(&stderr.join().unwrap()).trim().to_string();
        Err(format!("The ffmpeg child process returned an error exit code ({status}).\n\n{stderr}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AAC_STEREO: &str = "codec_name=aac\nsample_rate=44100\nchannels=2\nduration=N/A\nduration=5.011000\n";

    #[test]
    fn probe_reads_the_stream_and_prefers_the_container_duration() {
        let probe = parse_probe(AAC_STEREO).unwrap();

        assert_eq!(probe, Probe { channels: 2, codec: String::from("aac"), duration: 5.011, sample_rate: 44100 });
    }

    #[test]
    fn probe_keeps_the_stream_duration_when_the_container_has_none() {
        let probe = parse_probe("codec_name=alac\nsample_rate=48000\nchannels=2\nduration=12.5\nduration=N/A\n").unwrap();

        assert_eq!(probe.duration, 12.5);
        assert_eq!(probe.codec, "alac");
    }

    #[test]
    fn probe_rejects_output_without_an_audio_stream() {
        assert!(parse_probe("duration=5.0\n").is_err());
        assert!(parse_probe("").is_err());
    }

    #[test]
    fn probe_rejects_zero_length_audio() {
        let error = parse_probe("codec_name=aac\nsample_rate=44100\nchannels=2\nduration=0.000000\n").unwrap_err();

        assert_eq!(error, ZERO_LENGTH_MESSAGE);
    }

    #[test]
    fn samples_are_little_endian_f32_and_a_partial_trailing_sample_is_dropped() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0.5f32.to_le_bytes());
        bytes.extend_from_slice(&(-1.0f32).to_le_bytes());
        bytes.extend_from_slice(&[1, 2]);

        assert_eq!(samples_from_f32le(&bytes), vec![0.5, -1.0]);
    }

    #[cfg(unix)]
    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.arg("-c").arg(script);
        command
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_finishes_returns_its_output() {
        let output = run_limited(sh("printf hello"), Duration::from_secs(5), 100).unwrap();

        assert_eq!(output, b"hello");
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_outlives_the_deadline_is_killed() {
        let started = Instant::now();
        let error = run_limited(sh("sleep 30"), Duration::from_millis(300), 100).unwrap_err();

        assert!(error.contains("timed out"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_writes_too_much_is_killed() {
        let started = Instant::now();
        let error = run_limited(sh("yes"), Duration::from_secs(20), 1000).unwrap_err();

        assert!(error.contains("more output than is allowed"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_command_reports_what_it_said() {
        let error = run_limited(sh("echo boom >&2; exit 3"), Duration::from_secs(5), 100).unwrap_err();

        assert!(error.contains("boom"), "{error}");
        assert!(error.contains("error exit code"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_cannot_start_is_an_error() {
        let error = run_limited(Command::new("/nonexistent/ffmpeg"), Duration::from_secs(5), 100).unwrap_err();

        assert!(error.contains("could not be executed"), "{error}");
    }
}
